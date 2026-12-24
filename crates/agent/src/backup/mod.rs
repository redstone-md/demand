//! Snapshots of server data in the owner's storage: restic repositories written with `rustic_core` through
//! OpenDAL, straight from this machine. See `docs/domains/storage.md`.
//!
//! The agent runs each request in a child process (`demand-agent backup-worker`) at idle priority, so
//! chunking and compression do not slow a game and their memory goes back to the system afterwards.

mod check;
mod progress;
mod repository;
mod restore;
pub mod retention;
mod room;
mod snapshot;
mod verify;
pub mod worker;

use std::path::Path;

use anyhow::{Context, Result};
use demand_backup_core::SharedToken;
use demand_protocol::v1::{BackupRequest, SnapshotList, backup_request, backup_update};

pub use check::{discard_trial, sweep_trials};
pub use progress::Emit;
use progress::Reporter;

/// Runs one request and returns its result, or the error as `Error`. `data` is the server's data directory,
/// `cache` where rustic keeps its local cache, `token` the newest access token of a drive.
pub fn execute(
    request: &BackupRequest,
    data: &Path,
    cache: &Path,
    token: &SharedToken,
    emit: Emit,
) -> backup_update::Body {
    match run(request, data, cache, token, emit) {
        Ok(body) => body,
        Err(error) => backup_update::Body::Error(format!("{error:#}")),
    }
}

fn run(
    request: &BackupRequest,
    data: &Path,
    cache: &Path,
    token: &SharedToken,
    emit: Emit,
) -> Result<backup_update::Body> {
    let repository = request.repository.as_ref().context("the request names no repository")?;
    let reporter = Reporter::new(emit);
    let store = || repository::store(repository, Some(cache), token, &reporter);
    Ok(match request.op.as_ref().context("the request names no operation")? {
        backup_request::Op::Snapshot(op) => {
            let free = room::free(op, repository);
            backup_update::Body::Snapshot(snapshot::take(&store, data, &request.server_id, op, free, &reporter)?)
        }
        backup_request::Op::Restore(op) => {
            restore::restore(store()?, data, op, &reporter)?;
            backup_update::Body::Done(true)
        }
        backup_request::Op::List(_) => {
            let store = store()?;
            let backend = store.backend.clone();
            // A first backup that failed before its snapshot still left packs, so existence decides, not
            // the snapshot count; an absent location is not listed at all.
            let exists = store.exists()?;
            let snapshots = restore::list(store)?;
            let repository_bytes = if exists { demand_backup_core::size(backend.as_ref())? } else { 0 };
            let space = repository::space(repository);
            backup_update::Body::Snapshots(SnapshotList { snapshots, repository_bytes: Some(repository_bytes), space })
        }
        backup_request::Op::CheckSnapshot(_) => {
            // Without the cache: it would answer for files the storage has lost.
            let store = || repository::store(repository, None, token, &reporter);
            check::newest(&store, data, &reporter)?
        }
        backup_request::Op::Check(_) => {
            demand_backup_core::probe(&repository::location(repository)?)?;
            backup_update::Body::Done(true)
        }
        backup_request::Op::DeleteRepository(op) => {
            reporter.stage("delete");
            let location = repository::location(repository)?;
            demand_backup_core::delete_repository(&location, &request.server_id, op.must_exist)?;
            backup_update::Body::Done(true)
        }
    })
}
