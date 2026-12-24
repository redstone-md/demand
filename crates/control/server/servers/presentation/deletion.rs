//! Deleting a server, with its backups when asked. The backups go first and the server only after them, so a
//! failure leaves the server to try again from instead of data nobody can find.

use std::time::Duration;

use voltrs::prelude::*;

use super::access::server_for;
use crate::access::domain::Capability;
use crate::app::ResultExt;
use crate::art::Art;
use crate::art::domain::ArtScope;
use crate::auth::presentation::guards::{current_actor, signed_in};
use crate::bridges::Bridges;
use crate::crashes::Crashes;
use crate::jobs::Jobs;
use crate::launcher::Launcher;
use crate::lifecycle::Lifecycle;
use crate::machines::Machines;
use crate::machines::domain::RunPhase;
use crate::moves::Moves;
use crate::packs::Packs;
use crate::room::Room;
use crate::servers::Servers;
use crate::servers::domain::Server;
use crate::storage::Storage;
use crate::storage::application::{BackupServer, PurgeBlock, StoredBackups};

/// How long the page waits for the backups to go; proxies in front of the panel cut requests off at a minute
/// or more. The work goes on after that.
const WAIT: Duration = Duration::from_secs(50);

#[model]
pub struct DeleteServer {
    pub id: String,
    /// A checkbox: present when the backups go too.
    pub delete_backups: Option<String>,
}

#[model]
pub struct ServerDeletionId {
    pub id: String,
}

/// What the question before a deletion says.
#[model]
pub struct ServerDeletion {
    /// `None` when the server has no backups the viewer may delete.
    pub backups: Option<StoredBackups>,
}

#[action(guard = signed_in)]
async fn server_deletion(ctx: Ctx, input: ServerDeletionId) -> Result<ServerDeletion> {
    let server = server_for(&ctx, &input.id, Capability::ServerCreateDelete).await?;
    let allowed = current_actor(&ctx)?.can(&server.owner_id, Capability::ServerBackups, Some(&server.id));
    let backups = match &ctx.state::<Storage>().service {
        Some(storage) if allowed => storage.stored_backups(&backups_of(&server), running(&ctx, &server).await?).await?,
        _ => None,
    };
    Ok(ServerDeletion { backups })
}

#[action(guard = signed_in)]
async fn delete_server(ctx: Ctx, input: DeleteServer) -> Result<()> {
    let server = server_for(&ctx, &input.id, Capability::ServerCreateDelete).await?;
    if input.delete_backups.is_some_and(|value| value == "on" || value == "true") {
        let server = server_for(&ctx, &input.id, Capability::ServerBackups).await?;
        // A task of its own: a browser that leaves must not stop it between the backups and the server.
        let work = ctx.spawn(delete_with_backups(ctx.clone(), server));
        match tokio::time::timeout(WAIT, work).await {
            Ok(done) => done.or_internal("the deletion stopped early")??,
            Err(_) => return Err(Error::conflict(STILL_DELETING)),
        }
    } else {
        delete(&ctx, &server).await?;
    }
    ctx.revalidate_path("/servers");
    Err(redirect("/servers"))
}

async fn delete_with_backups(ctx: Ctx, server: Server) -> Result<()> {
    if running(&ctx, &server).await? {
        return Err(PurgeBlock::Running.into());
    }
    ctx.state::<Lifecycle>().ondemand.not_releasing(&server.id)?;
    ctx.state::<Lifecycle>().restarts.cancel(&server.id);
    let Some(purged) = ctx.state::<Storage>().service()?.purge(&backups_of(&server)).await? else {
        return delete(&ctx, &server).await;
    };
    let deleted = delete(&ctx, &server).await;
    purged.end(&deleted).await;
    deleted.map_err(|error| {
        Error::bad_request(format!("The backups are deleted, but the server is not: {}", error.message()))
    })
}

async fn delete(ctx: &Ctx, server: &Server) -> Result<()> {
    ctx.state::<Lifecycle>().restarts.cancel(&server.id);
    ctx.state::<Jobs>().service.forget(&server.id).await;
    ctx.state::<Servers>().service.delete(server, &ctx.state::<Machines>().service).await?;
    // The server is gone either way; a bridge left behind only keeps its port until the next change.
    if let Err(error) = ctx.state::<Bridges>().service.forget(&server.id, server.machine_id.as_deref()).await {
        voltrs::log::warn(&format!("server {}: bridge kept: {}", server.id, error.message()));
    }
    if let Err(error) = ctx.state::<Moves>().service.forget(&server.id).await {
        voltrs::log::warn(&format!("server {}: copies kept: {}", server.id, error.message()));
    }
    if let Err(error) = ctx.state::<Art>().service.forget(ArtScope::Server, &server.id).await {
        voltrs::log::warn(&format!("server {}: pictures kept: {}", server.id, error.message()));
    }
    if let Err(error) = ctx.state::<Room>().service.forget_server(&server.id).await {
        voltrs::log::warn(&format!("server {}: limit entry kept: {}", server.id, error.message()));
    }
    if let Err(error) = ctx.state::<Packs>().service().forget(&server.id).await {
        voltrs::log::warn(&format!("server {}: modpack kept: {}", server.id, error.message()));
    }
    if let Err(error) = ctx.state::<Launcher>().service.forget(&server.id).await {
        voltrs::log::warn(&format!("server {}: launcher entry kept: {}", server.id, error.message()));
    }
    if let Some(storage) = &ctx.state::<Storage>().service {
        // The server is already gone, so the delete stands; a row left behind is logged for the operator.
        if let Err(error) = storage.forget_server(&server.id).await {
            voltrs::log::warn(&format!("server {}: storage usage kept: {}", server.id, error.message()));
        }
    }
    if let Err(error) = ctx.state::<Crashes>().service.forget(&server.id).await {
        voltrs::log::warn(&format!("server {}: crash records kept: {}", server.id, error.message()));
    }
    crate::domains::presentation::refresh_later(ctx, &server.id);
    Ok(())
}

/// Whether the server runs or is about to, as far as its machine says.
async fn running(ctx: &Ctx, server: &Server) -> Result<bool> {
    let run = ctx.state::<Servers>().service.run(server, &ctx.state::<Machines>().service).await?;
    Ok(run.is_some_and(|run| !matches!(run.phase, RunPhase::Offline | RunPhase::Failed)))
}

fn backups_of(server: &Server) -> BackupServer {
    BackupServer::of(server)
}

const STILL_DELETING: &str =
    "The backups are still being deleted. The server disappears from the list once they are gone.";
