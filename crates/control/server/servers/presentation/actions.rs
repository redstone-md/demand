//! Actions of the server pages: create, save general and game settings, start and stop, delete. Owners and
//! admins act on a server.

use std::collections::BTreeMap;

use demand_eggs::Egg;

use voltrs::prelude::*;

use crate::app::Notice;
use crate::auth::presentation::guards::{current_user, signed_in};
use crate::bridges::Bridges;
use crate::games::Games;
use crate::lifecycle::Lifecycle;
use crate::machines::Machines;
use crate::machines::domain::ConsoleEvent;
use crate::servers::Servers;
use crate::servers::application::{AUTO_MACHINE, GeneralDraft, ServerDraft};
use crate::servers::domain::{IdlePolicy, Server};
use crate::storage::Storage;

/// The create form. Fields are text because flattened fields skip the form decoder's coercion.
#[model]
pub struct CreateServer {
    pub egg: String,
    pub name: String,
    #[serde(default)]
    pub image: String,
    pub memory: String,
    #[serde(default)]
    pub machine: String,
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

/// The general settings form.
#[model]
pub struct UpdateServer {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub image: String,
    pub memory: String,
    #[serde(default)]
    pub machine: String,
    pub port: String,
    #[serde(default)]
    pub idle_after: String,
    /// `sleep`, `release`, or empty for the default.
    #[serde(default)]
    pub idle_policy: String,
    /// `on` when the owner accepts the Minecraft EULA.
    #[serde(default)]
    pub eula: String,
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
    let owner = current_user(&ctx)?;
    let egg = ctx.state::<Games>().catalog.egg(&input.egg).await?.ok_or_else(Error::not_found)?;
    let general = GeneralDraft {
        name: input.name,
        image: input.image,
        memory: input.memory,
        machine: input.machine,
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
    let (server, egg) = editable(&ctx, &input.id).await?;
    let draft = GeneralDraft {
        name: input.name,
        image: input.image,
        memory: input.memory,
        machine: input.machine,
        port: input.port,
        idle_after: input.idle_after,
        idle_policy: input.idle_policy,
        eula: input.eula,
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
    let machines = &ctx.state::<Machines>().service;
    let previous_host = server.machine_id.clone();
    let server = ctx.state::<Servers>().service.update_general(server, egg.as_ref(), draft, machines).await?;
    ctx.state::<Bridges>().service.server_changed(&server.id, previous_host.as_deref()).await?;
    crate::domains::presentation::refresh_later(&ctx, &server.id);
    saved(&ctx, &server)
}

#[action(guard = signed_in)]
async fn update_server_variables(ctx: Ctx, input: UpdateServerVariables) -> Result<Notice> {
    let (server, egg) = editable(&ctx, &input.id).await?;
    let server = ctx.state::<Servers>().service.update_variables(server, egg.as_ref(), &input.fields).await?;
    saved(&ctx, &server)
}

#[action(guard = signed_in)]
async fn delete_server(ctx: Ctx, input: DeleteServer) -> Result<()> {
    let service = &ctx.state::<Servers>().service;
    let viewer = current_user(&ctx)?;
    let server = service.visible(&viewer, &input.id).await?;
    service.delete(&viewer, &server, &ctx.state::<Machines>().service).await?;
    // The server is gone either way; a bridge left behind only keeps its port until the next change.
    if let Err(error) = ctx.state::<Bridges>().service.forget(&server.id, server.machine_id.as_deref()).await {
        voltrs::log::warn(&format!("server {}: bridge kept: {}", server.id, error.message()));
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
    let (server, egg) = editable(&ctx, &input.id).await?;
    let service = &ctx.state::<Servers>().service;
    let machines = &ctx.state::<Machines>().service;
    let viewer = current_user(&ctx)?;
    let (message, event) = match input.action {
        Power::Start => {
            if ctx.state::<Storage>().service.as_ref().is_some_and(|storage| storage.busy(&server.id)) {
                return Err(Error::conflict("A backup or restore of this server is running; start it when it ends."));
            }
            ctx.state::<Lifecycle>().ondemand.not_releasing(&server.id)?;
            if service.needs_placement(&server, machines).await? {
                // The machine is billed to the owner's clouds, so only they create it from here.
                if viewer.id != server.owner_id {
                    return Err(Error::forbidden("Only the owner can create the machine of an automatic server."));
                }
                ctx.state::<Lifecycle>().ondemand.wake(&server, &viewer.name).await?;
                ctx.revalidate_path(&format!("/servers/{}", server.id));
                return Ok(Notice {
                    message: "Creating the machine; the server starts once its backup is restored.".into(),
                });
            }
            service.start(&server, egg.as_ref(), machines).await?;
            ("Starting.", ConsoleEvent::Start)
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

async fn has_backup_target(ctx: &Ctx, server_id: &str) -> Result<bool> {
    match &ctx.state::<Storage>().service {
        Some(storage) => storage.has_target(server_id).await,
        None => Ok(false),
    }
}

/// The server `id` if the viewer may change it, with its egg when the catalogue still has it.
async fn editable(ctx: &Ctx, id: &str) -> Result<(Server, Option<Egg>)> {
    let server = ctx.state::<Servers>().service.visible(&current_user(ctx)?, id).await?;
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
