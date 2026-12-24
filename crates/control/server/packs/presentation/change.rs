//! Changing the pack of a server: another version, or another pack altogether, also on a server that had none.

use std::time::Duration;

use demand_eggs::Egg;
use voltrs::log;
use voltrs::prelude::*;

use crate::access::domain::Capability;
use crate::app::{ResultExt, now};
use crate::auth::presentation::guards::signed_in;
use crate::games::Games;
use crate::machines::Machines;
use crate::machines::domain::{ConsoleEvent, RunPhase};
use crate::packs::Packs;
use crate::packs::application::Prepared;
use crate::packs::domain::{PackSource, ServerPack, set_aside};
use crate::saves::Saves;
use crate::saves::domain::GameRule;
use crate::servers::Servers;
use crate::servers::domain::Server;
use crate::servers::presentation::access::{audit, server_for};
use crate::storage::Storage;
use crate::storage::application::BackupServer;

/// How long the page waits for the snapshot; proxies in front of the panel cut requests off at a minute or more.
const WAIT: Duration = Duration::from_secs(50);
const STILL_SAVING: &str =
    "The server's files are still being put in order. The new version is saved once that is done.";
const SAVED: &str = "The next start installs the new version.";
const STOP_FIRST: &str = "Stop the server and make sure its machine is online first.";
const NOT_JAVA: &str = "Only Minecraft: Java Edition servers run modpacks.";

#[model]
pub struct UpdateServerPack {
    pub id: String,
    /// A version of the server's pack, as `pack_versions` lists it.
    pub version: String,
    /// `on` to take a snapshot first; needs a stopped server with a backup target.
    pub snapshot: Option<String>,
}

/// `project` and `version` are the source's ids, as `search_packs` and `pack_versions` give them.
#[model]
pub struct ChangeServerPack {
    pub id: String,
    pub source: PackSource,
    pub project: String,
    pub version: String,
    /// Take a snapshot first. This, `new_world` and `clean` need a stopped server; this one a backup target too.
    #[serde(default)]
    pub snapshot: bool,
    /// Start the pack in a new world; the one in play stays among the server's saves.
    #[serde(default)]
    pub new_world: bool,
    /// Move the mods, configs and scripts that are there now into a folder of their own.
    #[serde(default)]
    pub clean: bool,
    /// Give the server as much memory as `plan_pack` suggests, if it has less.
    #[serde(default)]
    pub memory: bool,
}

#[model]
pub struct PackChange {
    message: String,
    /// The change goes on in the background; the server has its old pack until it ends.
    pending: bool,
}

/// What happens to a stopped server's files before it gets the pack.
#[derive(Clone, Copy, Default)]
struct Before {
    snapshot: bool,
    new_world: bool,
    clean: bool,
}

/// Whether servers of `egg` can run a modpack.
pub fn takes_packs(egg: &Egg) -> bool {
    GameRule::of(egg).is_some_and(GameRule::is_java)
}

/// Changes the version of a server's pack; its next start installs it, with another loader or game when the
/// version needs one.
#[action(guard = signed_in)]
async fn update_server_pack(ctx: Ctx, input: UpdateServerPack) -> Result<PackChange> {
    let server = server_for(&ctx, &input.id, Capability::ServerSettings).await?;
    let packs = ctx.state::<Packs>().service();
    let pack = packs.of_server(&server.id).await?.ok_or_else(Error::not_found)?;
    let next = packs.prepare(pack.source, &pack.project, &input.version).await?;
    let snapshot = input.snapshot.is_some_and(|value| value == "on" || value == "true");
    change(ctx, server, next, Before { snapshot, ..Before::default() }, false).await
}

/// Makes a modpack the pack of a Minecraft: Java Edition server, whatever it runs now; its next start installs it.
#[action(guard = signed_in)]
async fn change_server_pack(ctx: Ctx, input: ChangeServerPack) -> Result<PackChange> {
    let server = server_for(&ctx, &input.id, Capability::ServerSettings).await?;
    if input.new_world || input.clean {
        server_for(&ctx, &input.id, Capability::ServerFiles).await?;
    }
    let egg = ctx.state::<Games>().catalog.egg(&server.egg_id).await?;
    if !egg.as_ref().is_some_and(takes_packs) {
        return Err(Error::bad_request(NOT_JAVA));
    }
    let next = ctx.state::<Packs>().service().prepare(input.source, &input.project, &input.version).await?;
    let before = Before { snapshot: input.snapshot, new_world: input.new_world, clean: input.clean };
    change(ctx, server, next, before, input.memory).await
}

async fn change(ctx: Ctx, server: Server, next: Prepared, before: Before, memory: bool) -> Result<PackChange> {
    let egg = ctx.state::<Games>().catalog.egg(next.egg).await?.ok_or_else(Error::not_found)?;
    let inner = ctx.clone();
    // A task of its own: a browser that leaves must not stop it between the snapshot and the change.
    let work = ctx.spawn(async move {
        let id = server.id.clone();
        let done = async {
            if before.snapshot {
                snapshot(&inner, &server).await?;
            }
            if before.new_world || before.clean {
                let now_on = inner.state::<Packs>().service().of_server(&id).await?;
                let version = |pack: &ServerPack| (pack.source, pack.project.clone(), pack.version.clone());
                let again = now_on.is_some_and(|pack| version(&pack) == version(&next.pack));
                let world = before.new_world.then_some(next.pack.title.as_str());
                let moves = if before.clean { set_aside(now(), again) } else { Vec::new() };
                inner.state::<Saves>().service.start_over(&server, world, moves).await?;
            }
            // Read again: its settings may have been saved during the snapshot.
            let server = server_for(&inner, &id, Capability::ServerSettings).await?;
            assign(&inner, server, &egg, next, memory).await
        };
        let done = done.await;
        if let Err(error) = &done {
            log::warn(&format!("server {id}: its modpack was not changed: {}", error.message()));
        }
        done
    });
    match tokio::time::timeout(WAIT, work).await {
        Ok(done) => done.or_internal("the update stopped early")??,
        Err(_) => return Ok(PackChange { message: STILL_SAVING.into(), pending: true }),
    }
    Ok(PackChange { message: SAVED.into(), pending: false })
}

async fn assign(ctx: &Ctx, server: Server, egg: &Egg, prepared: Prepared, memory: bool) -> Result<()> {
    let next = prepared.pack;
    let detail = format!("{} {}", next.title, next.version_name);
    let image = next.runtime.image(egg).unwrap_or_else(|| server.image.clone());
    let id = server.id.clone();
    let service = &ctx.state::<Servers>().service;
    let memory = memory.then_some(prepared.memory_mb);
    let changed = service.change_software(server, egg, image, &prepared.variables, memory).await?;
    ctx.state::<Packs>().service().assign(next, &id).await?;
    audit(ctx, &changed, ConsoleEvent::Settings, &detail);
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
