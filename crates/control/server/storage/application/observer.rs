//! Snapshots after a stop: when a server with "back up after every stop" stops cleanly, a snapshot job is
//! queued, and the machine is held awake until it ends.

use crate::machines::application::{Hold, StopObserver};
use crate::machines::domain::RunPhase;
use crate::storage::domain::snapshot_after_stop;
use voltrs::log;

use super::runner::JobRequest;
use super::{BackupServer, StorageService};

impl StopObserver for StorageService {
    fn touched(&self, server_id: &str) {
        self.changed(server_id);
    }

    fn stopped(&self, machine_id: &str, server_id: &str, before: RunPhase, after: RunPhase, hold: Hold) {
        let Some(me) = self.me.upgrade() else { return };
        let (machine_id, server_id) = (machine_id.to_owned(), server_id.to_owned());
        tokio::spawn(async move {
            let policy = match me.policies.get(&server_id).await {
                Ok(policy) => policy,
                Err(error) => return log::error(&format!("server {server_id} backups: {}", error.message())),
            };
            if !snapshot_after_stop(policy.as_ref(), before, after) || me.busy(&server_id) {
                return;
            }
            // The owner is not needed past this point: the policy was checked when it was saved.
            let server = BackupServer { id: server_id.clone(), owner_id: String::new(), machine_id: Some(machine_id) };
            if let Err(error) = me.enqueue(&server, JobRequest::Snapshot, hold).await {
                log::error(&format!("server {server_id}: cannot back up after the stop: {}", error.message()));
            }
        });
    }
}
