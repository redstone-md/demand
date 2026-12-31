//! The launcher tab of a server: its loader and actions. What concerns the server needs its settings capability;
//! players and invites are the owner's and need the one for members.

use std::time::Duration;

use voltrs::prelude::*;

use super::answer::service;
use super::pictures::backdrop;
use super::views::{FilesView, LauncherPlayerView, LauncherView, PeopleView, PlayerInviteView};
use crate::access::domain::Capability;
use crate::app::Notice;
use crate::auth::presentation::guards::{current_actor, full_access, signed_in};
use crate::bridges::Bridges;
use crate::games::Games;
use crate::launcher::application::NewInvite;
use crate::launcher::domain::{LauncherServer, Scene};
use crate::machines::domain::ConsoleEvent;
use crate::servers::application::java_properties;
use crate::servers::domain::Server;
use crate::servers::presentation::access::{audit, server_for};
use crate::servers::presentation::pages::{ServerDetailPage, detail};

const MAX_DESCRIPTION: usize = 300;
const READ: Duration = Duration::from_secs(2);
const ELSEWHERE: &str = "Only servers of the account that set this panel up can be in its launcher.";
const NO_JAVA: &str = "The launcher is for Minecraft Java servers.";

#[model]
struct LauncherPage {
    detail: ServerDetailPage,
    launcher: LauncherView,
}

#[model]
pub struct LauncherOf {
    /// The server's id.
    pub id: String,
}

#[model]
pub struct LauncherSettings {
    pub id: String,
    /// Lists the server in the launcher. From its next start on, only launcher players can join.
    pub enabled: bool,
    /// What the launcher says about the server.
    #[serde(default)]
    pub description: String,
    /// Players may add mods of their own.
    #[serde(default)]
    pub own_mods: bool,
    /// Players may add resource packs of their own; as before when left out.
    pub own_resource_packs: Option<bool>,
    /// Players may add shaders of their own; as before when left out.
    pub own_shaders: Option<bool>,
    /// What players see behind the server: `mine`, `deep`, `forest`, `desert` or `snow` for a landscape of the
    /// launcher, `banner` for the server's banner from the panel; as before when left out.
    pub scene: Option<String>,
    /// Pressing Play starts the server while it sleeps.
    pub starts: bool,
}

#[model]
pub struct InvitePlayer {
    /// The one name the code is for; empty for any name.
    #[serde(default)]
    pub name: String,
    /// Accounts a code for any name can make.
    #[serde(default)]
    pub uses: u32,
    pub days: u32,
}

#[model]
pub struct PlayerRef {
    /// The launcher player's id.
    pub id: String,
}

#[model]
pub struct BlockPlayer {
    pub id: String,
    pub blocked: bool,
}

/// A code the player sets a new password with in the launcher, within a day.
#[model]
pub struct ResetCode {
    pub name: String,
    pub code: String,
}

#[loader("/servers/[id]/launcher", guard = signed_in, guard = full_access)]
async fn launcher(ctx: Ctx) -> Result<LauncherPage> {
    let id = ctx.param("id").unwrap_or_default().to_owned();
    let detail = detail(&ctx, Capability::ServerSettings).await?;
    let server = server_for(&ctx, &id, Capability::ServerSettings).await?;
    Ok(LauncherPage { launcher: view(&ctx, &server).await?, detail })
}

pub(super) async fn view(ctx: &Ctx, server: &Server) -> Result<LauncherView> {
    let service = service(ctx);
    let stored = service.server(&server.id).await?;
    let mut view = LauncherView::new(service.address(), stored);
    let owner = service.owner().await?;
    view.available = server.owner_id == owner;
    view.banner = Some(backdrop(ctx, server, None).await?);
    if view.enabled {
        let content = service.content(&server.id).await;
        view.files = Some(FilesView::new(content.as_deref(), service.build_state(&server.id)));
    }
    view.wakes = ctx.state::<Bridges>().service.get(&server.id).await?.is_some_and(|bridge| bridge.wakes);
    if !view.enabled {
        // The page does not wait long for a machine that is slow to answer.
        let read = tokio::time::timeout(READ, service.checks_accounts(server));
        view.checks_accounts = read.await.unwrap_or_default();
    }
    if view.available && current_actor(ctx)?.can(&owner, Capability::MembersManage, None) {
        view.people = Some(people(ctx).await?);
    }
    Ok(view)
}

/// Who may play through the launcher, on every server in it.
pub(super) async fn people(ctx: &Ctx) -> Result<PeopleView> {
    let service = service(ctx);
    let (players, invites) = (service.players().await?, service.invites().await?);
    let worn = service.worn(&players).await?;
    Ok(PeopleView {
        players: players.into_iter().map(|player| LauncherPlayerView::new(player, &worn)).collect(),
        invites: invites.into_iter().map(Into::into).collect(),
    })
}

/// The server's place in the players' launcher, how far its files are, and who may play.
#[action(guard = signed_in)]
async fn launcher_state(ctx: Ctx, input: LauncherOf) -> Result<LauncherView> {
    let server = server_for(&ctx, &input.id, Capability::ServerSettings).await?;
    view(&ctx, &server).await
}

#[action(guard = signed_in)]
async fn set_launcher(ctx: Ctx, input: LauncherSettings) -> Result<LauncherView> {
    let server = server_for(&ctx, &input.id, Capability::ServerSettings).await?;
    let service = service(&ctx);
    let before = service.server(&server.id).await?;
    let was_on = before.as_ref().is_some_and(|before| before.enabled);
    if input.enabled && !was_on {
        if server.owner_id != service.owner().await? {
            return Err(Error::bad_request(ELSEWHERE));
        }
        let egg = ctx.state::<Games>().catalog.egg(&server.egg_id).await?;
        if !egg.as_ref().is_some_and(|egg| java_properties(egg).is_some()) {
            return Err(Error::bad_request(NO_JAVA));
        }
    }
    let description = input.description.trim();
    if description.chars().count() > MAX_DESCRIPTION {
        return Err(Error::validation([("description", format!("Use up to {MAX_DESCRIPTION} characters."))]));
    }
    let scene = match input.scene.as_deref() {
        None => before.as_ref().and_then(|before| before.scene),
        Some("banner") => None,
        Some(name) => Some(Scene::parse(name).ok_or_else(|| Error::bad_request("There is no such landscape."))?),
    };
    let own = before.as_ref().map_or((true, true), |before| (before.own_resource_packs, before.own_shaders));
    let (online_before, address, restore) = match before {
        // Turned on again before a start put the old check back: what it was before still holds.
        Some(before) => (before.online_before, before.address, !input.enabled && (was_on || before.restore)),
        None => (None, None, false),
    };
    let stored = LauncherServer {
        server_id: server.id.clone(),
        owner_id: server.owner_id.clone(),
        enabled: input.enabled,
        description: description.to_owned(),
        own_mods: input.own_mods,
        own_resource_packs: input.own_resource_packs.unwrap_or(own.0),
        own_shaders: input.own_shaders.unwrap_or(own.1),
        starts: input.starts,
        online_before,
        restore,
        address,
        scene,
    };
    service.save(&stored).await?;
    if input.enabled != was_on {
        let what = if input.enabled { "launcher on" } else { "launcher off" };
        audit(&ctx, &server, ConsoleEvent::Settings, what);
    }
    if input.enabled {
        service.build(&server.id, false)?;
    }
    view(&ctx, &server).await
}

/// Gathers the files players need for the server again.
#[action(guard = signed_in)]
async fn rebuild_launcher(ctx: Ctx, input: LauncherOf) -> Result<LauncherView> {
    let server = server_for(&ctx, &input.id, Capability::ServerSettings).await?;
    if service(&ctx).server(&server.id).await?.is_some_and(|listed| listed.enabled) {
        service(&ctx).build(&server.id, true)?;
    }
    view(&ctx, &server).await
}

/// The viewer manages the people of the account whose servers the launcher shows.
pub(super) async fn manages(ctx: &Ctx) -> Result<()> {
    let owner = service(ctx).owner().await?;
    current_actor(ctx)?.require(&owner, Capability::MembersManage, None)
}

/// Makes a code a player registers in the launcher with.
#[action(guard = signed_in)]
async fn invite_player(ctx: Ctx, input: InvitePlayer) -> Result<PlayerInviteView> {
    manages(&ctx).await?;
    let new = NewInvite { name: Some(input.name), uses: input.uses, days: input.days };
    Ok(service(&ctx).invite(new).await?.into())
}

#[action(guard = signed_in)]
async fn revoke_player_invite(ctx: Ctx, input: PlayerRef) -> Result<Notice> {
    manages(&ctx).await?;
    service(&ctx).revoke_invite(&input.id).await?;
    Ok(Notice { message: "Deleted.".into() })
}

#[action(guard = signed_in)]
async fn reset_player_password(ctx: Ctx, input: PlayerRef) -> Result<ResetCode> {
    manages(&ctx).await?;
    let (player, code) = service(&ctx).reset_code(&input.id).await?;
    Ok(ResetCode { name: player.name, code })
}

#[action(guard = signed_in)]
async fn block_launcher_player(ctx: Ctx, input: BlockPlayer) -> Result<Notice> {
    manages(&ctx).await?;
    let player = service(&ctx).block(&input.id, input.blocked).await?;
    Ok(Notice { message: player.name })
}

/// Deletes a launcher player's account. What they have on the servers stays with the name.
#[action(guard = signed_in)]
async fn delete_launcher_player(ctx: Ctx, input: PlayerRef) -> Result<Notice> {
    manages(&ctx).await?;
    let player = service(&ctx).remove(&input.id).await?;
    Ok(Notice { message: player.name })
}
