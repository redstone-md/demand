//! Running jobs: the request goes to the server's agent, which works straight against
//! the storage and streams its progress back. The machine stays awake until the job ends.

use std::time::Duration;

use demand_protocol::FILES_BUSY;
use demand_protocol::v1::{
    BackupRequest, RestoreSnapshot, TakeSnapshot, backup_repository, backup_request, backup_update,
};
use voltrs::{Error, Result, log};

use super::policy::NO_STORAGE;
use super::space::Room;
use super::{BackupJob, BackupJobKind, BackupServer, StorageService};
use crate::jobs::domain::Job;
use crate::machines::application::Hold;
use crate::storage::domain::{BackupPolicy, StorageTarget};

/// What to run.
#[derive(Clone, Debug)]
pub enum JobRequest {
    Snapshot {
        /// The server crashed; see `AfterStop::Crashed`.
        after_crash: bool,
    },
    /// A snapshot id, or `None` for the latest.
    Restore(Option<String>),
}

impl StorageService {
    /// Queues a job on the server's machine; `hold` keeps that machine awake until the job ends.
    pub async fn enqueue(&self, server: &BackupServer, request: JobRequest, hold: Hold) -> Result<BackupJob> {
        let machine_id = server.machine_id.clone().ok_or_else(|| Error::bad_request(NO_MACHINE))?;
        let target_id = self.policies.get(&server.id).await?.and_then(|policy| policy.target_id);
        let target = self.targets.get(target_id.as_deref().unwrap_or_default()).await?;
        let target = target.ok_or_else(|| Error::bad_request(NO_STORAGE))?;
        // Held by the job until it ends, so concurrent backups to one Demand storage count each other.
        let room = match request {
            JobRequest::Snapshot { .. } => self.ensure_room(&target, server).await?,
            JobRequest::Restore(_) => Room::default(),
        };
        let kind = match request {
            JobRequest::Snapshot { .. } => BackupJobKind::Snapshot,
            JobRequest::Restore(_) => BackupJobKind::Restore,
        };
        let job = self.jobs.open(&server.id, kind).ok_or_else(|| Error::conflict(BUSY))?;
        let me = self.me.upgrade().ok_or_else(|| Error::internal("backups are shutting down"))?;
        let (id, server_id) = (job.id, server.id.clone());
        self.job_changed(&machine_id, &server_id);
        tokio::spawn(async move {
            let queue = me.queue(&server_id);
            let _turn = queue.lock().await;
            // Only a snapshot is taken again after a restart of Demand: a restore could undo what was played since.
            let record = match request {
                JobRequest::Snapshot { after_crash } => Some(Job::backup(&server_id, after_crash)),
                JobRequest::Restore(_) => None,
            };
            let work = me.drive(id, &server_id, &machine_id, request, room.free_bytes);
            let outcome = match (record, me.records.get()) {
                (Some(job), Some(records)) => records.keep(job, work).await,
                _ => work.await,
            };
            if let Err(error) = &outcome {
                log::info(&format!("backup job of server {server_id} failed: {}", error.message()));
                if kind == BackupJobKind::Snapshot {
                    me.tell_failed(&server_id, error);
                }
            }
            me.jobs.finish(id, &outcome);
            me.job_changed(&machine_id, &server_id);
            drop(room);
            drop(hold);
        });
        Ok(job)
    }

    /// Whether a snapshot or restore of the server waits, runs or is about to be queued, so it must not start.
    pub fn busy(&self, server_id: &str) -> bool {
        self.jobs.busy(server_id) || self.deciding.held(server_id)
    }

    pub fn jobs(&self, server_id: &str) -> Vec<BackupJob> {
        self.jobs.of_server(server_id)
    }

    /// Sends the job a fresh drive token from its own task, so worker updates keep flowing meanwhile and a
    /// refresh that rotates the refresh token finishes storing it even if the job ends first.
    fn renew(&self, target: &StorageTarget, server_id: &str, machine_id: &str, request_id: u64) {
        let (Some(me), Ok(fleet)) = (self.me.upgrade(), self.fleet().cloned()) else { return };
        let (target, server_id, machine_id) = (target.clone(), server_id.to_owned(), machine_id.to_owned());
        tokio::spawn(async move {
            match me.access_token(&target).await {
                Ok(token) => fleet.backup_token(&machine_id, request_id, token).await,
                Err(error) => {
                    log::info(&format!("backup job of server {server_id}: no fresh token: {}", error.message()))
                }
            }
        });
    }

    /// Runs the job; `free_bytes` is what a snapshot may take of the storage, when known.
    async fn drive(
        &self,
        job: u64,
        server_id: &str,
        machine_id: &str,
        request: JobRequest,
        free_bytes: Option<u64>,
    ) -> Result<()> {
        let (policy, target, password) = self.opened(server_id).await?;
        let op = match &request {
            // Exclusions come from egg overlays once they define `backup.exclude`; no egg does yet.
            JobRequest::Snapshot { after_crash } => backup_request::Op::Snapshot(TakeSnapshot {
                keep_snapshots: policy.keep_snapshots,
                exclude: Vec::new(),
                after_crash: *after_crash,
                free_bytes,
                repair: self.is_broken(server_id).await?,
            }),
            JobRequest::Restore(id) => {
                backup_request::Op::Restore(RestoreSnapshot { snapshot_id: id.clone().unwrap_or_default() })
            }
        };
        // A running server writes on, so only a snapshot of a stopped one can hold everything.
        let settled = self.stopped(machine_id, server_id)?.then(|| self.changes.count(server_id));
        // An agent goes on with a job through a restart of Demand, which then knows nothing of it.
        while let Err(error) = self.run(job, &target, server_id, machine_id, password.clone(), op.clone()).await {
            if !error.message().contains(FILES_BUSY) {
                return Err(error);
            }
            tokio::time::sleep(BUSY_PAUSE).await;
        }
        match (&request, settled) {
            // Either way the files now are what the latest snapshot holds.
            (JobRequest::Snapshot { .. } | JobRequest::Restore(None), Some(changes)) => {
                self.matches_latest(server_id, changes).await?;
            }
            (JobRequest::Restore(Some(_)), _) => self.changed(server_id),
            _ => {}
        }
        // The list changed; read it now, while the machine is still held awake.
        let _ = self.refresh(server_id, machine_id).await;
        Ok(())
    }

    /// The server's settings, its storage and its repository's password.
    pub(super) async fn opened(&self, server_id: &str) -> Result<(BackupPolicy, StorageTarget, String)> {
        let policy = self.policies.get(server_id).await?.ok_or_else(|| Error::bad_request(NO_STORAGE))?;
        let target_id = policy.target_id.as_deref().ok_or_else(|| Error::bad_request(NO_STORAGE))?;
        let target = self.targets.get(target_id).await?.ok_or_else(|| Error::bad_request(NO_STORAGE))?;
        let password = self.sealer.open(&policy.sealed_password)?;
        Ok((policy, target, password))
    }

    /// Has machine `machine_id` do `op` on the server's repository and follows it as job `job` to its end.
    pub(super) async fn run(
        &self,
        job: u64,
        target: &StorageTarget,
        server_id: &str,
        machine_id: &str,
        password: String,
        op: backup_request::Op,
    ) -> Result<backup_update::Body> {
        let repository = self.repository(target, server_id, password).await?;
        let renews = matches!(repository.location, Some(backup_repository::Location::Oauth(_)));
        let message = BackupRequest {
            request_id: 0,
            server_id: server_id.to_owned(),
            repository: Some(repository),
            op: Some(op),
        };
        let fleet = self.fleet()?;
        let mut stream = fleet.backup(machine_id, message).await?;
        let mut renew = tokio::time::interval_at(tokio::time::Instant::now() + RENEW, RENEW);
        loop {
            let body = tokio::select! {
                body = stream.recv() => body,
                _ = renew.tick(), if renews => {
                    self.renew(target, server_id, machine_id, stream.id);
                    continue;
                }
            };
            let Some(body) = body else { break };
            match body {
                backup_update::Body::Progress(progress) => self.jobs.progress(job, progress),
                backup_update::Body::Error(error) => return Err(Error::bad_request(error)),
                result => return Ok(result),
            }
        }
        Err(Error::bad_request("The machine disconnected before the job ended."))
    }
}

/// Between two tries while the agent still holds the files for an earlier job.
const BUSY_PAUSE: Duration = Duration::from_secs(5);
/// How often a job on a drive gets a fresh token. [`StorageService::access_token`] gives tokens at least
/// 30 minutes of life, so the agent always holds a valid one.
const RENEW: Duration = Duration::from_secs(20 * 60);
const _: () = assert!(RENEW.as_secs() < super::access::MIN_LIFE.as_secs());
pub(super) const NO_MACHINE: &str = "Choose a machine for this server in its settings first.";
pub(super) const BUSY: &str = "A backup or restore of this server is already running.";
