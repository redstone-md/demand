//! Backups as the on-demand cycle uses them: a verified snapshot before a machine is released, and the
//! latest snapshot restored onto the next machine. Both wait for the job to end.

use std::time::Duration;

use voltrs::{Error, Result};

use super::jobs::BackupJobState;
use super::runner::JobRequest;
use super::{BackupJobKind, BackupServer, StorageService};
use crate::machines::application::Hold;
use crate::machines::domain::RunPhase;
use crate::storage::domain::StorageKind;

const POLL: Duration = Duration::from_secs(2);
/// A job that has not ended by then is treated as failed; the machine is kept.
const LIMIT: Duration = Duration::from_secs(6 * 3600);

impl StorageService {
    /// Whether the server backs up somewhere, which releasing its machine requires.
    pub async fn has_target(&self, server_id: &str) -> Result<bool> {
        Ok(self.policies.get(server_id).await?.is_some_and(|policy| policy.target_id.is_some()))
    }

    /// Whether it backs up to somewhere other than a folder of its machine, which would go with the machine.
    pub async fn has_remote_target(&self, server_id: &str) -> Result<bool> {
        let policy = self.policies.get(server_id).await?;
        let Some(target_id) = policy.and_then(|policy| policy.target_id) else { return Ok(false) };
        Ok(self.targets.get(&target_id).await?.is_some_and(|target| target.kind != StorageKind::Local))
    }

    /// Takes a snapshot and waits for it to be written and verified. A snapshot already queued by "back
    /// up after every stop" counts: its outcome is this one's.
    pub async fn backup_and_wait(&self, server: &BackupServer, hold: Hold) -> Result<()> {
        let job = match self.jobs.active(&server.id) {
            Some(job) if job.kind == BackupJobKind::Snapshot => job,
            Some(_) => return Err(Error::conflict(BUSY)),
            None => {
                match self.enqueue(server, JobRequest::Snapshot { after_crash: self.crashed(server) }, hold).await {
                    // The after-stop snapshot was queued between the look and this one.
                    Err(error) if error.status() == voltrs::StatusCode::CONFLICT => {
                        self.jobs.active(&server.id).filter(|job| job.kind == BackupJobKind::Snapshot).ok_or(error)?
                    }
                    other => other.inspect_err(|error| self.not_queued(&server.id, error))?,
                }
            }
        };
        self.wait(job.id).await
    }

    /// A backup nobody asked for by hand could not even be queued. A conflict means another one runs.
    pub(super) fn not_queued(&self, server_id: &str, error: &Error) {
        if error.status() != voltrs::StatusCode::CONFLICT {
            self.tell_failed(server_id, error);
        }
    }

    /// Whether the server's machine reports it crashed, so its files may be half written.
    fn crashed(&self, server: &BackupServer) -> bool {
        let run = |machine: &str| self.fleet().ok()?.live().server_run(machine, &server.id).flatten();
        server.machine_id.as_deref().and_then(run).is_some_and(|run| run.phase == RunPhase::Failed)
    }

    /// Whether the server's storage holds a snapshot to restore, asked through the agent on its machine.
    pub async fn has_snapshots(&self, server: &BackupServer) -> Result<bool> {
        if !self.has_target(&server.id).await? {
            return Ok(false);
        }
        Ok(self.snapshots(server, true).await?.is_some_and(|list| !list.is_empty()))
    }

    /// Restores the latest snapshot onto the server's machine and waits for it to end.
    pub async fn restore_and_wait(&self, server: &BackupServer, hold: Hold) -> Result<()> {
        let job = self.enqueue(server, JobRequest::Restore(None), hold).await?;
        self.wait(job.id).await
    }

    async fn wait(&self, job_id: u64) -> Result<()> {
        let ended = tokio::time::timeout(LIMIT, async {
            loop {
                match self.jobs.get(job_id) {
                    Some(job) if job.state == BackupJobState::Done => return Ok(()),
                    Some(job) if job.state == BackupJobState::Failed => return Err(Error::bad_request(job.error)),
                    Some(_) => tokio::time::sleep(POLL).await,
                    None => return Err(Error::internal("the backup job was forgotten before it ended")),
                }
            }
        });
        ended.await.map_err(|_| Error::bad_request("The backup job did not end within 6 hours."))?
    }
}

const BUSY: &str = "A restore of this server is running.";
