//! Actions of the server pages: create, save general and game settings. Each needs
//! its capability on the server; owners and instance admins have them all.

use std::collections::BTreeMap;

use demand_eggs::Egg;

use voltrs::prelude::*;

use super::access::{audit, server_for};
use crate::access::domain::{Actor, Capability};
use crate::access::presentation::owners::owner_for;
use crate::app::Notice;
use crate::auth::presentation::guards::{current_actor, signed_in};
use crate::auth::presentation::local_path;
use crate::bridges::Bridges;
use crate::bridges::presentation::{entrance, join};
use crate::games::Games;
use crate::lifecycle::Lifecycle;
use crate::machines::Machines;
use crate::machines::domain::ConsoleEvent;
use crate::moves::Moves;
use crate::servers::Servers;
use crate::servers::application::{AUTO_MACHINE, CLOUD_MACHINE, GeneralDraft, ServerDraft};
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
    /// The port the form proposed. When `port` differs, the owner chose it and it stays as it is; empty from a
    /// client that shows none.
    #[serde(default)]
    pub port_shown: String,
    #[serde(default)]
    pub idle_after: String,
    /// `on` when the owner accepts the Minecraft EULA.
    #[serde(default)]
    pub eula: String,
    /// `on` to start the server when a player joins, where its machine can wait for them: players then get
    /// `port`, and the game one behind it.
    #[serde(default)]
    pub wake_on_join: String,
    /// `on` when Demand restarts the server after a crash.
    #[serde(default)]
    pub auto_restart: String,
    /// Local path to open afterwards instead of the server, for the setup wizard.
    #[serde(default)]
    pub next: String,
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
    /// `sleep`, `release`, or `auto` for the default; absent keeps the choice, as for `idle_after`.
    pub idle_policy: Option<String>,
    /// `on` when the owner accepts the Minecraft EULA. An `Option`, as the form leaves out a box without a tick.
    pub eula: Option<String>,
    /// `on` to start the server when a player joins; applied only when it differs from `wake_shown`, what
    /// the form showed (`on` or `off`), so a client that sends neither changes nothing.
    pub wake_on_join: Option<String>,
    pub wake_shown: Option<String>,
    /// `on` when Demand restarts the server after a crash.
    pub auto_restart: Option<String>,
}

/// The game settings form: the egg variables, as `var.<ENV>` fields.
#[model]
pub struct UpdateServerVariables {
    pub id: String,
    #[serde(flatten)]
    pub fields: BTreeMap<String, String>,
}

#[action(guard = signed_in)]
async fn create_server(ctx: Ctx, input: CreateServer) -> Result<()> {
    let next = input.next.clone();
    let server = create(&ctx, input).await?;
    let next = local_path(Some(&next), &format!("/servers/{}", server.id));
    // The wizard returns to the page the form is on, which the browser would show as it was.
    ctx.revalidate_path(&next);
    Err(redirect(next))
}

/// Creates a server for the viewer, or for an account they may create servers in.
pub async fn create(ctx: &Ctx, mut input: CreateServer) -> Result<Server> {
    let actor = current_actor(ctx)?;
    let owner = owner_for(ctx, &actor, Some(&input.owner), Capability::ServerCreateDelete).await?;
    if input.machine.trim() == CLOUD_MACHINE {
        may_keep_in_cloud(&actor, &owner.id)?;
    }
    let egg = ctx.state::<Games>().catalog.egg(&input.egg).await?.ok_or_else(Error::not_found)?;
    let waits = input.wake_on_join == "on" && input.idle_after.trim() != "0";
    let service = &ctx.state::<Servers>().service;
    let machines = &ctx.state::<Machines>().service;
    if input.machine.trim() == CLOUD_MACHINE {
        // The form does not know yet where the server goes, so it shows ports that are free everywhere.
        let mut shown = service.new_ports(&owner.id, &egg, machines, false).await?;
        shown.port = input.port_shown.trim().parse().unwrap_or(shown.port);
        let cloud = service.new_ports(&owner.id, &egg, machines, true).await?;
        shown.replace(&cloud, &mut input.port, &mut input.fields);
    }
    let place = join::Place { machine: &input.machine, memory: &input.memory, port: &input.port };
    // At the entrance its port is the one in the form, wherever it runs.
    let fronted = ctx.state::<Bridges>().service.entrance_of(&owner.id).await?.is_some();
    let front = if waits && !fronted { join::Front::of(ctx, &owner.id, &egg, place).await? } else { None };
    let general = GeneralDraft {
        name: input.name,
        image: input.image,
        memory: input.memory,
        machine: input.machine,
        market: input.market,
        port: front.as_ref().map_or(input.port, |front| front.behind.to_string()),
        idle_after: input.idle_after,
        idle_policy: String::new(),
        eula: input.eula,
        auto_restart: input.auto_restart,
    };
    let draft = ServerDraft { general, fields: input.fields };
    let server = service.create(&owner, &egg, draft, machines).await?;
    if fronted {
        // Games whose form has no such box start for players whenever they may sleep.
        let sleeps = server.idle_after > 0 && !join::java(ctx, &server).await?;
        entrance::give_address(ctx, &server, waits || sleeps).await;
    }
    if let Some(front) = front {
        front.open(ctx, &server).await;
    }
    ctx.revalidate_path("/servers");
    Ok(server)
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
        // Kept when the client does not name them: the other choice could delete the machine at the next stop.
        idle_after: input.idle_after.unwrap_or_else(|| server.idle_after.to_string()),
        idle_policy: input
            .idle_policy
            .unwrap_or_else(|| server.idle_policy.map(|policy| policy.as_str().to_owned()).unwrap_or_default()),
        eula: input.eula.unwrap_or_default(),
        auto_restart: input.auto_restart.unwrap_or_default(),
    };
    if draft.idle_policy.trim() == IdlePolicy::Release.as_str() {
        if ![AUTO_MACHINE, CLOUD_MACHINE].contains(&draft.machine.trim()) {
            return Err(Error::validation([(
                "idlePolicy",
                "Release needs automatic placement: a chosen machine is not placed again at the next start",
            )]));
        }
        let backed_up = if draft.machine.trim() == CLOUD_MACHINE {
            ctx.state::<Storage>().has_remote_target(&server.id).await?
        } else {
            ctx.state::<Lifecycle>().ondemand.backup_outlives(&server).await?
        };
        if !backed_up {
            return Err(Error::validation([(
                "idlePolicy",
                "Choose a storage outside the machine on the Backups tab first: release deletes the machine",
            )]));
        }
    }
    let machines = &ctx.state::<Machines>().service;
    if draft.machine.trim() == CLOUD_MACHINE && !server.auto_cloud {
        may_keep_in_cloud(&current_actor(&ctx)?, &server.owner_id)?;
    }
    let previous_host = server.machine_id.clone();
    let before = server.clone();
    let server = ctx.state::<Servers>().service.update_general(server, egg.as_ref(), draft, machines).await?;
    // Its files stay where they are and come along at the next start.
    ctx.state::<Moves>().service.redirect(&before, &server).await?;
    let bridges = &ctx.state::<Bridges>().service;
    bridges.follow_port(&before, &server).await?;
    bridges.follow_server(&server, previous_host.as_deref()).await;
    bridges.server_changed(&server.id, previous_host.as_deref()).await?;
    let wakes = input.wake_on_join.as_deref() == Some("on");
    if input.wake_shown.is_some_and(|shown| !shown.is_empty() && (shown == "on") != wakes) {
        join::switch(&ctx, &server, wakes).await?;
    }
    audit(&ctx, &server, ConsoleEvent::Settings, "general");
    crate::domains::presentation::refresh_later(&ctx, &server.id);
    saved(&ctx, &server)
}

#[action(guard = signed_in)]
async fn update_server_variables(ctx: Ctx, input: UpdateServerVariables) -> Result<Notice> {
    let (server, egg) = editable(&ctx, &input.id, Capability::ServerSettings).await?;
    let server = ctx.state::<Servers>().service.update_variables(server, egg.as_ref(), &input.fields).await?;
    // They name ports of the game, which its address at the entrance carries too.
    ctx.state::<Bridges>().service.server_changed(&server.id, None).await?;
    audit(&ctx, &server, ConsoleEvent::Settings, "variables");
    saved(&ctx, &server)
}

/// Whoever may start a server kept in the cloud creates its machine at the owner's cost, so only the owner or
/// someone managing their clouds puts one there.
fn may_keep_in_cloud(actor: &Actor, owner_id: &str) -> Result<()> {
    if actor.can(owner_id, Capability::CloudsManage, None) {
        return Ok(());
    }
    Err(Error::validation([("machine", "Only the owner, or someone managing their clouds, can choose the cloud")]))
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
