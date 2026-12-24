//! The pack of an existing server: what is installed, whether something newer is out, and changing the version.

use std::time::Duration;

use demand_eggs::Egg;
use voltrs::prelude::*;

use crate::access::domain::Capability;
use crate::app::{Notice, ResultExt};
use crate::auth::presentation::guards::{current_actor, signed_in};
use crate::games::Games;
use crate::machines::Machines;
use crate::machines::domain::{ConsoleEvent, RunPhase};
use crate::packs::Packs;
use crate::packs::application::Prepared;
use crate::packs::domain::{Loader, PackSource, PackVersion, ServerPack};
use crate::servers::Servers;
use crate::servers::domain::Server;
use crate::servers::presentation::access::{audit, server_for};
use crate::storage::Storage;
use crate::storage::application::BackupServer;

/// How long the page waits for the snapshot; proxies in front of the panel cut requests off at a minute or more.
const WAIT: Duration = Duration::from_secs(50);
const STILL_SAVING: &str = "The snapshot is still being taken. The new version is saved once it is done.";
const SAVED: &str = "The next start installs the new version.";

#[model]
pub struct ServerPackId {
    pub id: String,
}

#[model]
pub struct UpdateServerPack {
    pub id: String,
    /// A version of the server's pack, as `pack_versions` lists it.
    pub version: String,
    /// `on` to take a snapshot first; needs a stopped server with a backup target.
    pub snapshot: Option<String>,
}

#[model]
pub struct ServerPackView {
    source: PackSource,
    project: String,
    version: String,
    title: String,
    version_name: String,
    /// `None` when the pack brought its own.
    loader: Option<Loader>,
    loader_version: String,
    game_version: String,
    /// False until a start has installed this version.
    installed: bool,
    can_change: bool,
}

/// What the source says about the server's pack now.
#[model]
pub struct ServerPackNews {
    icon: Option<String>,
    url: String,
    /// A newer version for the same game and loader.
    latest: Option<PackVersion>,
    /// Whether a snapshot can be taken before an update: the server has a backup target the viewer may use.
    can_snapshot: bool,
}

impl ServerPackView {
    /// The pack `server` was made from; `None` for other servers.
    pub async fn of(ctx: &Ctx, server: &Server, can_change: bool) -> Result<Option<Self>> {
        let packs = ctx.state::<Packs>().service();
        let Some(pack) = packs.of_server(&server.id).await? else { return Ok(None) };
        let run = ctx.state::<Servers>().service.run(server, &ctx.state::<Machines>().service).await?;
        let past = |phase| matches!(phase, RunPhase::Starting | RunPhase::Online | RunPhase::Stopping);
        let running = packs.starts(&server.id, &pack.version) && run.is_some_and(|run| past(run.phase));
        let installed = pack.installed_on.is_some() || running;
        Ok(Some(Self::new(pack, installed, can_change)))
    }

    fn new(pack: ServerPack, installed: bool, can_change: bool) -> Self {
        Self {
            loader: pack.loader(),
            source: pack.source,
            project: pack.project,
            version: pack.version,
            title: pack.title,
            version_name: pack.version_name,
            loader_version: pack.runtime.loader_version,
            game_version: pack.runtime.game_version,
            installed,
            can_change,
        }
    }
}

/// Whether the server's pack has a newer version.
#[action(guard = signed_in)]
async fn check_server_pack(ctx: Ctx, input: ServerPackId) -> Result<ServerPackNews> {
    let server = server_for(&ctx, &input.id, Capability::ServerView).await?;
    let packs = ctx.state::<Packs>().service();
    let pack = packs.of_server(&server.id).await?.ok_or_else(Error::not_found)?;
    let (details, latest) = tokio::try_join!(packs.card(pack.source, &pack.project), packs.update_for(&pack))?;
    let allowed = current_actor(&ctx)?.can(&server.owner_id, Capability::ServerBackups, Some(&server.id));
    let can_snapshot = match &ctx.state::<Storage>().service {
        Some(storage) if allowed => storage.has_target(&server.id).await?,
        _ => false,
    };
    Ok(ServerPackNews { icon: details.icon, url: details.url, latest, can_snapshot })
}

/// Changes the version of a server's pack; its next start installs it, with another loader or game when the
/// version needs one.
#[action(guard = signed_in)]
async fn update_server_pack(ctx: Ctx, input: UpdateServerPack) -> Result<Notice> {
    let server = server_for(&ctx, &input.id, Capability::ServerSettings).await?;
    let packs = ctx.state::<Packs>().service();
    let pack = packs.of_server(&server.id).await?.ok_or_else(Error::not_found)?;
    let next = packs.prepare(pack.source, &pack.project, &input.version).await?;
    let egg = ctx.state::<Games>().catalog.egg(next.egg).await?.ok_or_else(Error::not_found)?;
    let change = change(ctx.clone(), server.clone(), egg, next);
    if !input.snapshot.is_some_and(|value| value == "on" || value == "true") {
        change.await?;
        return Ok(Notice { message: SAVED.into() });
    }
    let (snapshot_ctx, server) = (ctx.clone(), server);
    // A task of its own: a browser that leaves must not stop it between the snapshot and the change.
    let work = ctx.spawn(async move {
        snapshot(&snapshot_ctx, &server).await?;
        change.await
    });
    match tokio::time::timeout(WAIT, work).await {
        Ok(done) => done.or_internal("the update stopped early")??,
        Err(_) => return Ok(Notice { message: STILL_SAVING.into() }),
    }
    Ok(Notice { message: SAVED.into() })
}

async fn change(ctx: Ctx, server: Server, egg: Egg, prepared: Prepared) -> Result<()> {
    let next = prepared.pack;
    let detail = format!("{} {}", next.title, next.version_name);
    let image = next.runtime.image(&egg).unwrap_or_else(|| server.image.clone());
    let id = server.id.clone();
    let service = &ctx.state::<Servers>().service;
    let changed = service.change_software(server, &egg, image, &prepared.variables).await?;
    ctx.state::<Packs>().service().assign(next, &id).await?;
    audit(&ctx, &changed, ConsoleEvent::Settings, &detail);
    ctx.revalidate_prefix(&format!("/servers/{id}"));
    Ok(())
}

async fn snapshot(ctx: &Ctx, server: &Server) -> Result<()> {
    let server = server_for(ctx, &server.id, Capability::ServerBackups).await?;
    let machines = &ctx.state::<Machines>().service;
    let run = ctx.state::<Servers>().service.run(&server, machines).await?;
    let machine = server
        .machine_id
        .clone()
        .filter(|_| run.is_some_and(|run| matches!(run.phase, RunPhase::Offline | RunPhase::Failed)));
    let machine = machine.ok_or_else(|| Error::bad_request(STOP_FIRST))?;
    let hold = machines.hold(&machine);
    let target = BackupServer { id: server.id.clone(), owner_id: server.owner_id.clone(), machine_id: Some(machine) };
    ctx.state::<Storage>().service()?.backup_and_wait(&target, hold).await
}

const STOP_FIRST: &str = "Stop the server and make sure its machine is online first.";
