//! The players tab: who plays now, and for Minecraft Java the whitelist, operators and bans.

use voltrs::prelude::*;

use super::access::{audit, server_for};
use super::pages::{ServerDetailPage, detail};
use super::view::PlayersView;
use crate::access::domain::Capability;
use crate::app::Notice;
use crate::auth::presentation::guards::{current_actor, current_user, signed_in};
use crate::bridges::Bridges;
use crate::games::Games;
use crate::lifecycle::Lifecycle;
use crate::machines::Machines;
use crate::machines::domain::{ConsoleEvent, RunPhase};
use crate::servers::Servers;
use crate::servers::application::{
    CountGap, ListEntry, PlayerChange, PlayerList, PlayerSource, count_gap, java_properties, player_source,
};
use crate::servers::domain::Server;

/// Either lets a viewer see the lists: the console prints them, the settings hold them.
const LISTS: [Capability; 2] = [Capability::ServerConsole, Capability::ServerSettings];

#[model]
struct PlayersPage {
    detail: ServerDetailPage,
    /// How the game reports players; `None` when Demand cannot count them.
    source: Option<PlayerSource>,
    /// Why an online server has no count; `None` when it has one or is not online.
    gap: Option<CountGap>,
    /// Whether to show the lists: Minecraft Java, for a viewer with the console or the settings.
    lists: bool,
}

#[loader("/servers/[id]/players", guard = signed_in)]
async fn players(ctx: Ctx) -> Result<PlayersPage> {
    let detail = detail(&ctx, Capability::ServerView).await?;
    let server = server_for(&ctx, ctx.param("id").unwrap_or_default(), Capability::ServerView).await?;
    let machines = &ctx.state::<Machines>().service;
    let egg = ctx.state::<Games>().catalog.egg(&server.egg_id).await?;
    let online = ctx.state::<Servers>().service.run(&server, machines).await?;
    let online = online.is_some_and(|run| run.phase == RunPhase::Online);
    let counted = PlayersView::of(&server, machines, &ctx.state::<Lifecycle>().idle).is_some();
    let agent = server.machine_id.as_deref().map(|id| machines.live().player_queries(id)).unwrap_or_default();
    let gap = match &egg {
        _ if !online || counted => None,
        Some(egg) => Some(count_gap(egg, &server, &agent)),
        None => Some(CountGap::Unsupported),
    };
    Ok(PlayersPage {
        detail,
        source: egg.as_ref().and_then(player_source),
        gap,
        lists: egg.as_ref().and_then(java_properties).is_some() && sees_lists(&ctx, &server)?,
    })
}

#[model]
pub struct PlayersRef {
    pub id: String,
}

/// The lists as the machine has them now.
#[model]
pub struct PlayerListsView {
    pub whitelist: Vec<ListEntry>,
    pub operators: Vec<ListEntry>,
    pub bans: Vec<ListEntry>,
    /// Whether the server lets in only whitelisted players; `None` before it wrote `server.properties`.
    pub whitelist_on: Option<bool>,
}

/// What to do with a player.
#[model]
#[derive(Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum PlayerAction {
    Add,
    Remove,
    Kick,
}

#[model]
pub struct ManagePlayer {
    pub id: String,
    pub name: String,
    pub action: PlayerAction,
    /// The list to add to or remove from; not used by a kick.
    pub list: Option<PlayerList>,
    /// Why the player is banned.
    pub reason: Option<String>,
}

/// The whitelist, operators and bans of a Minecraft Java server.
#[action(guard = signed_in)]
async fn read_player_lists(ctx: Ctx, input: PlayersRef) -> Result<PlayerListsView> {
    let server = java_server(&ctx, &input.id).await?;
    if !sees_lists(&ctx, &server)? {
        current_actor(&ctx)?.require(&server.owner_id, Capability::ServerConsole, Some(&server.id))?;
    }
    let lists = ctx.state::<Servers>().service.player_lists(&server, &ctx.state::<Machines>().service).await?;
    Ok(PlayerListsView {
        whitelist: lists.whitelist,
        operators: lists.operators,
        bans: lists.bans,
        whitelist_on: lists.whitelist_on,
    })
}

/// Kicks a player, or puts them on a list or takes them off. On a running server these are console commands
/// and need the console; on a stopped one players can only be removed, which needs the settings.
#[action(guard = signed_in)]
async fn manage_player(ctx: Ctx, input: ManagePlayer) -> Result<Notice> {
    let service = &ctx.state::<Servers>().service;
    let machines = &ctx.state::<Machines>().service;
    let server = java_server(&ctx, &input.id).await?;
    let list = || input.list.ok_or_else(|| Error::validation([("list", "Choose a list")]));
    let change = match input.action {
        PlayerAction::Kick => PlayerChange::Kick,
        PlayerAction::Add => PlayerChange::Add { list: list()?, reason: input.reason.clone().unwrap_or_default() },
        PlayerAction::Remove => PlayerChange::Remove { list: list()? },
    };
    let online = service.run(&server, machines).await?.is_some_and(|run| run.phase == RunPhase::Online);
    let actor = current_actor(&ctx)?;
    match change {
        PlayerChange::Remove { list } if !online => {
            actor.require(&server.owner_id, Capability::ServerSettings, Some(&server.id))?;
            service.unlist_player(&server, machines, &input.name, list).await?;
            audit(&ctx, &server, ConsoleEvent::Files, list.file());
        }
        change => {
            actor.require(&server.owner_id, Capability::ServerConsole, Some(&server.id))?;
            service.command_player(&server, machines, &input.name, change, &current_user(&ctx)?.name).await?;
        }
    }
    if let Err(error) = ctx.state::<Bridges>().service.whitelist_changed(&server.id).await {
        voltrs::log::warn(&format!("server {}: whitelist not read again: {}", server.id, error.message()));
    }
    Ok(Notice { message: "Saved.".into() })
}

/// The server if the viewer may see it and it runs Minecraft Java; other games keep no such lists.
async fn java_server(ctx: &Ctx, id: &str) -> Result<Server> {
    let server = server_for(ctx, id, Capability::ServerView).await?;
    let egg = ctx.state::<Games>().catalog.egg(&server.egg_id).await?;
    egg.as_ref().and_then(java_properties).ok_or_else(Error::not_found)?;
    Ok(server)
}

fn sees_lists(ctx: &Ctx, server: &Server) -> Result<bool> {
    let actor = current_actor(ctx)?;
    Ok(LISTS.into_iter().any(|capability| actor.can(&server.owner_id, capability, Some(&server.id))))
}
