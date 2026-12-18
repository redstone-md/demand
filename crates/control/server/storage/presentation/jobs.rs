//! Snapshot and restore jobs of a server: start them and poll their progress.

use voltrs::prelude::*;

use super::backups::{backup_server, stopped};
use crate::auth::presentation::guards::signed_in;
use crate::machines::Machines;
use crate::storage::Storage;
use crate::storage::application::{BackupJob, JobRequest};

#[model]
pub struct BackupServerId {
    pub id: String,
}

#[model]
pub struct RestoreServer {
    pub id: String,
    /// Empty for the latest snapshot.
    #[serde(default)]
    pub snapshot_id: String,
}

#[model]
pub struct BackupJobs {
    pub jobs: Vec<BackupJob>,
}

#[action(guard = signed_in)]
async fn server_backup_jobs(ctx: Ctx, input: BackupServerId) -> Result<BackupJobs> {
    let server = backup_server(&ctx, &input.id).await?;
    Ok(BackupJobs { jobs: ctx.state::<Storage>().service()?.jobs(&server.id) })
}

#[action(guard = signed_in)]
async fn back_up_server(ctx: Ctx, input: BackupServerId) -> Result<BackupJob> {
    run(&ctx, &input.id, JobRequest::Snapshot).await
}

#[action(guard = signed_in)]
async fn restore_server(ctx: Ctx, input: RestoreServer) -> Result<BackupJob> {
    let snapshot = Some(input.snapshot_id.trim().to_owned()).filter(|id| !id.is_empty());
    if snapshot.as_ref().is_some_and(|id| !id.chars().all(|c| c.is_ascii_hexdigit())) {
        return Err(Error::bad_request("Choose a snapshot from the list."));
    }
    run(&ctx, &input.id, JobRequest::Restore(snapshot)).await
}

/// Both jobs need the server stopped on a connected machine.
async fn run(ctx: &Ctx, id: &str, request: JobRequest) -> Result<BackupJob> {
    let server = backup_server(ctx, id).await?;
    if !stopped(ctx, id).await? {
        return Err(Error::bad_request("Stop the server and make sure its machine is online first."));
    }
    let machine_id = server.machine_id.as_deref().unwrap_or_default();
    let hold = ctx.state::<Machines>().service.hold(machine_id);
    ctx.state::<Storage>().service()?.enqueue(&server, request, hold).await
}
