//! Snapshots after a stop or a crash: when a server with "back up after every stop" ends, a snapshot job is
//! queued, and the machine is held awake until it ends. A crashed server's snapshot is marked, since its files
//! may be half written.

use std::collections::HashSet;
use std::sync::{Arc, Mutex, PoisonError};

use demand_protocol::v1::Feature;
use voltrs::log;

use crate::machines::application::{Hold, StopObserver};
use crate::machines::domain::RunPhase;
use crate::storage::domain::{AfterStop, snapshot_after_stop};

use super::runner::JobRequest;
use super::{BackupServer, StorageService};

/// Servers that just ended, whose snapshot is not queued yet. They count as busy, so nothing starts one in the
/// moment between its end and the snapshot.
#[derive(Default)]
pub struct Settling(Arc<Mutex<HashSet<String>>>);

impl Settling {
    fn mark(&self, server_id: &str) -> Mark {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).insert(server_id.to_owned());
        Mark { servers: self.0.clone(), server_id: server_id.to_owned() }
    }

    pub fn contains(&self, server_id: &str) -> bool {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).contains(server_id)
    }
}

/// Unmarks its server when dropped.
struct Mark {
    servers: Arc<Mutex<HashSet<String>>>,
    server_id: String,
}

impl Drop for Mark {
    fn drop(&mut self) {
        self.servers.lock().unwrap_or_else(PoisonError::into_inner).remove(&self.server_id);
    }
}

impl StopObserver for StorageService {
    fn stopped(&self, machine_id: &str, server_id: &str, before: RunPhase, after: RunPhase, hold: Hold) {
        let Some(me) = self.me.upgrade() else { return };
        let mark = self.settling.mark(server_id);
        let (machine_id, server_id) = (machine_id.to_owned(), server_id.to_owned());
        tokio::spawn(async move {
            let _mark = mark;
            if let Err(error) = me.after_stop(&machine_id, &server_id, before, after, hold).await {
                log::error(&format!("server {server_id}: cannot back up after the stop: {}", error.message()));
            }
        });
    }
}

impl StorageService {
    async fn after_stop(
        &self,
        machine_id: &str,
        server_id: &str,
        before: RunPhase,
        after: RunPhase,
        hold: Hold,
    ) -> voltrs::Result<()> {
        let policy = self.policies.get(server_id).await?;
        let Some(ended) = snapshot_after_stop(policy.as_ref(), before, after) else { return Ok(()) };
        if self.jobs.busy(server_id) {
            return Ok(());
        }
        let after_crash = ended == AfterStop::Crashed;
        if after_crash && self.fleet()?.lacks(machine_id, Feature::CrashSnapshots) {
            // It would take the snapshot unmarked, and its rotation would push out one of a clean stop.
            log::info(&format!("server {server_id} crashed: no backup, the agent of {machine_id} is too old"));
            return Ok(());
        }
        // The owner is not needed past this point: the policy was checked when it was saved.
        let server =
            BackupServer { id: server_id.to_owned(), owner_id: String::new(), machine_id: Some(machine_id.to_owned()) };
        self.enqueue(&server, JobRequest::Snapshot { after_crash }, hold).await.map(drop)
    }
}
