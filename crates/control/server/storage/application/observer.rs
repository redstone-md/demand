//! Snapshots after a stop or a crash: when a server with "back up after every stop" ends, a snapshot job is
//! queued, and the machine is held awake until it ends. A crashed server's snapshot is marked, since its files
//! may be half written. Also tells another module when jobs begin and end.

use std::sync::Arc;

use demand_protocol::v1::Feature;
use voltrs::log;

use crate::machines::application::{Hold, StopObserver};
use crate::machines::domain::RunPhase;
use crate::storage::domain::{AfterStop, snapshot_after_stop};

use super::runner::JobRequest;
use super::{BackupServer, StorageService};

impl StopObserver for StorageService {
    fn touched(&self, server_id: &str) {
        self.changed(server_id);
    }

    fn stopped(&self, machine_id: &str, server_id: &str, before: RunPhase, after: RunPhase, hold: Hold) {
        let Some(me) = self.me.upgrade() else { return };
        let (machine_id, server_id) = (machine_id.to_owned(), server_id.to_owned());
        // Busy from this moment: a start between the stop and the job would change the files under it.
        let deciding = me.deciding.take(&server_id);
        tokio::spawn(async move {
            if let Err(error) = me.after_stop(&machine_id, &server_id, before, after, hold).await {
                log::error(&format!("server {server_id}: cannot back up after the stop: {}", error.message()));
                me.not_queued(&server_id, &error);
            }
            drop(deciding);
            me.job_changed(&machine_id, &server_id);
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

    /// Lets another module follow backup jobs; set once.
    pub fn set_job_observer(&self, observer: Arc<dyn JobObserver>) {
        let _ = self.job_observer.set(observer);
    }

    pub(super) fn job_changed(&self, machine_id: &str, server_id: &str) {
        if let Some(observer) = self.job_observer.get() {
            observer.job_changed(machine_id, server_id);
        }
    }
}

/// Told when a backup or restore of a server began or ended. Called while the job still holds the machine
/// awake, so implementations take a hold of their own if they need one, return at once and work in tasks.
pub trait JobObserver: Send + Sync {
    fn job_changed(&self, machine_id: &str, server_id: &str);
}
