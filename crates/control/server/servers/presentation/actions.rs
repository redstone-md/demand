//! Actions of the server pages: create, save general and game settings, start and stop, delete. Each needs
//! its capability on the server; owners and instance admins have them all.

use std::collections::BTreeMap;

use demand_eggs::Egg;

use voltrs::prelude::*;

use super::access::{audit, server_for};
use crate::access::domain::Capability;
use crate::access::presentation::owners::owner_for;
use crate::app::Notice;
use crate::art::Art;
use crate::art::domain::ArtScope;
use crate::auth::presentation::guards::{current_actor, signed_in};
use crate::bridges::Bridges;
use crate::games::Games;
use crate::libraries::Libraries;
use crate::libraries::application::{Launch, Started, Starter};
use crate::libraries::presentation::view::visible_names;
use crate::machines::Machines;
use crate::machines::domain::ConsoleEvent;
use crate::servers::Servers;
use crate::servers::application::{AUTO_MACHINE, GeneralDraft, ServerDraft};
use crate::servers::domain::{IdlePolicy, Server};
use crate::storage::Storage;

/// The create form. Fields are text because flattened fields skip the form decoder's coercion.
#[model]
pub struct CreateServer {
    /// The account the server goes to; empty for the viewer's own.
    #[serde(default)]
    pub owner: String,
    pub egg: String,
    pub name: String,
    #[serde(default)]
    pub image: String,
    pub memory: String,
    #[serde(default)]
    pub machine: String,
    /// `spot` buys an automatic server's machine as spot; empty or `ondemand` does not.
    #[serde(default)]
    pub market: String,
    pub port: String,
    #[serde(default)]
    pub idle_after: String,
    /// `on` when the owner accepts the Minecraft EULA.
    #[serde(default)]
    pub eula: String,
    /// Egg variables, as `var.<ENV>` fields.
    #[serde(flatten)]
    pub fields: BTreeMap<String, String>,
}

/// The general settings form. Fields a game or placement does not show are absent; the form decoder accepts
/// that only for options.
#[model]
pub struct UpdateServer {
    pub id: String,
    pub name: String,
    pub image: Option<String>,
    pub memory: String,
    pub machine: Option<String>,
    /// `spot` buys an automatic server's machine as spot; empty or `ondemand` does not.
    pub market: Option<String>,
    pub port: String,
    pub idle_after: Option<String>,
    /// `sleep`, `release`, or empty for the default.
    pub idle_policy: Option<String>,
    /// `on` when the owner accepts the Minecraft EULA.
    pub eula: Option<String>,
}

/// The game settings form: the egg variables, as `var.<ENV>` fields.
#[model]
pub struct UpdateServerVariables {
    pub id: String,
    #[serde(flatten)]
    pub fields: BTreeMap<String, String>,
}

#[model]
pub struct DeleteServer {
    pub id: String,
}

#[model]
#[derive(Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Power {
    Start,
    /// The egg's stop command, then a kill after a grace period.
    Stop,
    /// Ends the process at once; unsaved progress is lost.
    Kill,
}

#[model]
pub struct PowerServer {
    pub id: String,
    pub action: Power,
}

#[action(guard = signed_in)]
async fn create_server(ctx: Ctx, input: CreateServer) -> Result<()> {
    let actor = current_actor(&ctx)?;
    let owner = owner_for(&ctx, &actor, Some(&input.owner), Capability::ServerCreateDelete).await?;
    let egg = ctx.state::<Games>().catalog.egg(&input.egg).await?.ok_or_else(Error::not_found)?;
    let general = GeneralDraft {
        name: input.name,
        image: input.image,
        memory: input.memory,
        machine: input.machine,
        market: input.market,
        port: input.port,
        idle_after: input.idle_after,
        idle_policy: String::new(),
        eula: input.eula,
    };
    let draft = ServerDraft { general, fields: input.fields };
    let machines = &ctx.state::<Machines>().service;
    let server = ctx.state::<Servers>().service.create(&owner, &egg, draft, machines).await?;
    ctx.revalidate_path("/servers");
    Err(redirect(format!("/servers/{}", server.id)))
}

#[action(guard = signed_in)]
async fn update_server(ctx: Ctx, input: UpdateServer) -> Result<Notice> {
    let (server, egg) = editable(&ctx, &input.id, Capability::ServerSettings).await?;
    let draft = GeneralDraft {
        name: input.name,
        image: input.image.unwrap_or_default(),
        memory: input.memory,
        machine: input.machine.unwrap_or_default(),
        market: input.market.unwrap_or_default(),
        port: input.port,
        idle_after: input.idle_after.unwrap_or_default(),
        idle_policy: input.idle_policy.unwrap_or_default(),
        eula: input.eula.unwrap_or_default(),
    };
    if draft.idle_policy.trim() == IdlePolicy::Release.as_str() {
        if draft.machine.trim() != AUTO_MACHINE {
            return Err(Error::validation([(
                "idlePolicy",
                "Release needs automatic placement: a chosen machine is not placed again at the next start",
            )]));
        }
        if !has_backup_target(&ctx, &server.id).await? {
            return Err(Error::validation([(
                "idlePolicy",
                "Choose a storage on the Backups tab first: release deletes the machine",
            )]));
        }
    }
    ctx.state::<Libraries>().service.check_move(&server, &draft.machine).await?;
    let machines = &ctx.state::<Machines>().service;
    let previous_host = server.machine_id.clone();
    let server = ctx.state::<Servers>().service.update_general(server, egg.as_ref(), draft, machines).await?;
    ctx.state::<Bridges>().service.server_changed(&server.id, previous_host.as_deref()).await?;
    audit(&ctx, &server, ConsoleEvent::Settings, "general");
    crate::domains::presentation::refresh_later(&ctx, &server.id);
    saved(&ctx, &server)
}

#[action(guard = signed_in)]
async fn update_server_variables(ctx: Ctx, input: UpdateServerVariables) -> Result<Notice> {
    let (server, egg) = editable(&ctx, &input.id, Capability::ServerSettings).await?;
    let server = ctx.state::<Servers>().service.update_variables(server, egg.as_ref(), &input.fields).await?;
    audit(&ctx, &server, ConsoleEvent::Settings, "variables");
    saved(&ctx, &server)
}

#[action(guard = signed_in)]
async fn delete_server(ctx: Ctx, input: DeleteServer) -> Result<()> {
    let service = &ctx.state::<Servers>().service;
    let server = server_for(&ctx, &input.id, Capability::ServerCreateDelete).await?;
    service.delete(&server, &ctx.state::<Machines>().service).await?;
    // The server is gone either way; a bridge left behind only keeps its port until the next change.
    if let Err(error) = ctx.state::<Bridges>().service.forget(&server.id, server.machine_id.as_deref()).await {
        voltrs::log::warn(&format!("server {}: bridge kept: {}", server.id, error.message()));
    }
    if let Err(error) = ctx.state::<Art>().service.forget(ArtScope::Server, &server.id).await {
        voltrs::log::warn(&format!("server {}: pictures kept: {}", server.id, error.message()));
    }
    if let Err(error) = ctx.state::<Libraries>().service.forget_server(&server.id).await {
        voltrs::log::warn(&format!("server {}: library entry kept: {}", server.id, error.message()));
    }
    if let Some(storage) = &ctx.state::<Storage>().service {
        // The server is already gone, so the delete stands; a row left behind is logged for the operator.
        if let Err(error) = storage.forget_server(&server.id).await {
            voltrs::log::warn(&format!("server {}: storage usage kept: {}", server.id, error.message()));
        }
    }
    crate::domains::presentation::refresh_later(&ctx, &server.id);
    ctx.revalidate_path("/servers");
    Err(redirect("/servers"))
}

#[action(guard = signed_in)]
async fn power_server(ctx: Ctx, input: PowerServer) -> Result<Notice> {
    let server = server_for(&ctx, &input.id, Capability::ServerPower).await?;
    let service = &ctx.state::<Servers>().service;
    let machines = &ctx.state::<Machines>().service;
    let libraries = &ctx.state::<Libraries>().service;
    let actor = current_actor(&ctx)?;
    let viewer = actor.user.clone();
    let (message, event) = match input.action {
        Power::Start => {
            if service.needs_placement(&server, machines).await? {
                // The machine is billed to the owner's clouds, so only they, or someone managing those clouds,
                // create it from here.
                if !actor.can(&server.owner_id, Capability::CloudsManage, None) {
                    return Err(Error::forbidden(
                        "Only the owner, or someone managing their clouds, can create the machine of this server.",
                    ));
                }
            }
            let started = libraries.start(&server, Starter { name: viewer.name, actor: Some(actor) }).await?;
            ctx.revalidate_path(&format!("/servers/{}", server.id));
            return Ok(Notice { message: started_message(&ctx, &server, started).await? });
        }
        Power::Stop | Power::Kill if libraries.cancel(&server.id) => {
            ctx.revalidate_path(&format!("/servers/{}", server.id));
            return Ok(Notice { message: "The start was called off.".into() });
        }
        Power::Stop => {
            service.stop(&server, false, machines).await?;
            ("Stopping.", ConsoleEvent::Stop)
        }
        Power::Kill => {
            service.stop(&server, true, machines).await?;
            ("Killed.", ConsoleEvent::Kill)
        }
    };
    service.note(&server, machines, event, &viewer.name);
    ctx.revalidate_path(&format!("/servers/{}", server.id));
    Ok(Notice { message: message.into() })
}

/// What the person who pressed Start reads: at once, on a new machine, or after others stop.
async fn started_message(ctx: &Ctx, server: &Server, started: Started) -> Result<String> {
    let leaving = match started {
        Started::Now(Launch::Started) => return Ok("Starting.".into()),
        Started::Now(Launch::Waking) => {
            return Ok("Creating the machine; the server starts once its backup is restored.".into());
        }
        Started::AfterStopping(leaving) => leaving,
    };
    let names = visible_names(ctx, &leaving).await?;
    Ok(match names.is_empty() {
        true => format!("Stopping another server, then starting {}.", server.name),
        false => format!("Stopping {}, then starting {}.", names.join(", "), server.name),
    })
}

async fn has_backup_target(ctx: &Ctx, server_id: &str) -> Result<bool> {
    match &ctx.state::<Storage>().service {
        Some(storage) => storage.has_target(server_id).await,
        None => Ok(false),
    }
}

/// The server `id` if the viewer may use `capability` on it, with its egg when the catalogue still has it.
async fn editable(ctx: &Ctx, id: &str, capability: Capability) -> Result<(Server, Option<Egg>)> {
    let server = server_for(ctx, id, capability).await?;
    let egg = ctx.state::<Games>().catalog.egg(&server.egg_id).await?;
    Ok((server, egg))
}

fn saved(ctx: &Ctx, server: &Server) -> Result<Notice> {
    ctx.revalidate_path("/servers");
    for tab in ["", "/settings", "/game"] {
        ctx.revalidate_path(&format!("/servers/{}{tab}", server.id));
    }
    Ok(Notice { message: "Saved.".into() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_settings_form_of_a_game_that_cannot_sleep_or_needs_no_eula_is_accepted() {
        let form = b"id=s1&name=Valheim&memory=4096&machine=&port=2456";
        let input: UpdateServer = voltrs::form::from_bytes(form).unwrap();
        assert_eq!((input.port.as_str(), input.idle_after, input.eula), ("2456", None, None));
    }
}
