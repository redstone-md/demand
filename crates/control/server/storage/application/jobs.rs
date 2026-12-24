//! Snapshot, restore and check jobs, run one at a time per server; the Backups tab polls their progress. Jobs live
//! in memory and are forgotten a few minutes after they end.

use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use demand_protocol::v1::BackupProgress;
use tokio::sync::Notify;
use voltrs::prelude::*;

use crate::app::now;

/// Why a check ended without a verdict when something else needed the server.
pub const GAVE_WAY: &str = "The check gave way to the server and runs another time.";

/// How long a finished job stays visible, in seconds.
const KEEP_FINISHED: i64 = 600;

#[model]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum BackupJobKind {
    Snapshot,
    Restore,
    /// Deletes the repository, before its server is deleted.
    Delete,
    /// Restores the newest snapshot on trial. It gives way to any other job and to a start.
    Check,
}

#[model]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum BackupJobState {
    Queued,
    Running,
    Done,
    Failed,
    /// A check that ended without a verdict; the error says why.
    Postponed,
}

#[model]
#[derive(Clone, Debug)]
pub struct BackupJob {
    pub id: u64,
    pub server_id: String,
    pub kind: BackupJobKind,
    pub state: BackupJobState,
    /// What the agent does now: scan, repair, backup, verify, forget, prepare, restore, delete, trial,
    /// compare, diagnose.
    pub stage: String,
    /// From 0 to 100, within the stage.
    pub percent: u8,
    pub bytes_done: u64,
    pub bytes_total: u64,
    /// Why it failed or was postponed; empty otherwise.
    pub error: String,
    /// Unix seconds.
    pub started_at: i64,
    /// Unix seconds; 0 while it runs.
    pub finished_at: i64,
}

#[derive(Default)]
pub struct Jobs {
    next: AtomicU64,
    jobs: Mutex<HashMap<u64, BackupJob>>,
    /// Wakes those who wait for a check to be postponed.
    postponed: Notify,
}

impl Jobs {
    /// Queues a job, unless one of the server waits or runs. A check that does is postponed for it.
    pub fn open(&self, server_id: &str, kind: BackupJobKind) -> Option<BackupJob> {
        let mut jobs = self.lock();
        let current = jobs.values_mut().find(|job| job.server_id == server_id && active(job.state));
        match current {
            Some(job) if job.kind == BackupJobKind::Check && kind != BackupJobKind::Check => {
                give_up(job, GAVE_WAY);
                self.postponed.notify_waiters();
            }
            Some(_) => return None,
            None => {}
        }
        let job = BackupJob {
            id: self.next.fetch_add(1, Ordering::Relaxed) + 1,
            server_id: server_id.to_owned(),
            kind,
            state: BackupJobState::Queued,
            stage: String::new(),
            percent: 0,
            bytes_done: 0,
            bytes_total: 0,
            error: String::new(),
            started_at: now(),
            finished_at: 0,
        };
        jobs.insert(job.id, job.clone());
        Some(job)
    }

    pub fn progress(&self, id: u64, progress: BackupProgress) {
        if let Some(job) = self.lock().get_mut(&id).filter(|job| active(job.state)) {
            job.state = BackupJobState::Running;
            job.stage = progress.stage;
            job.percent = progress.percent.min(100) as u8;
            job.bytes_done = progress.bytes_done;
            job.bytes_total = progress.bytes_total;
        }
    }

    /// Ends a check without a verdict.
    pub fn postpone(&self, id: u64, why: &str) {
        if let Some(job) = self.lock().get_mut(&id).filter(|job| active(job.state)) {
            give_up(job, why);
        }
        self.postponed.notify_waiters();
    }

    /// Returns once job `id` no longer waits or runs.
    pub async fn postponed(&self, id: u64) {
        loop {
            let mut changed = std::pin::pin!(self.postponed.notified());
            // Listens before it looks, so a change in between is not missed.
            changed.as_mut().enable();
            if !self.running(id) {
                return;
            }
            changed.await;
        }
    }

    /// Whether job `id` waits or runs.
    pub fn running(&self, id: u64) -> bool {
        self.lock().get(&id).is_some_and(|job| active(job.state))
    }

    pub fn finish(&self, id: u64, outcome: &Result<()>) {
        if let Some(job) = self.lock().get_mut(&id).filter(|job| active(job.state)) {
            job.finished_at = now();
            match outcome {
                Ok(()) => {
                    job.state = BackupJobState::Done;
                    job.percent = 100;
                }
                Err(error) => {
                    job.state = BackupJobState::Failed;
                    job.error = error.message().to_owned();
                }
            }
        }
    }

    /// The server's jobs, oldest first; long-finished ones are dropped on the way.
    pub fn of_server(&self, server_id: &str) -> Vec<BackupJob> {
        let cutoff = now() - KEEP_FINISHED;
        let mut jobs = self.lock();
        jobs.retain(|_, job| active(job.state) || job.finished_at > cutoff);
        let mut found: Vec<BackupJob> = jobs.values().filter(|job| job.server_id == server_id).cloned().collect();
        found.sort_by_key(|job| job.id);
        found
    }

    pub fn get(&self, id: u64) -> Option<BackupJob> {
        self.lock().get(&id).cloned()
    }

    /// The job of the server that waits or runs, if any; a check does not count, since it gives way.
    pub fn active(&self, server_id: &str) -> Option<BackupJob> {
        self.lock().values().find(|job| holds(job, server_id)).cloned()
    }

    /// Whether a job of the server waits or runs that the others have to wait for.
    pub fn busy(&self, server_id: &str) -> bool {
        self.lock().values().any(|job| holds(job, server_id))
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<u64, BackupJob>> {
        self.jobs.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

fn holds(job: &BackupJob, server_id: &str) -> bool {
    job.server_id == server_id && job.kind != BackupJobKind::Check && active(job.state)
}

fn give_up(job: &mut BackupJob, why: &str) {
    job.state = BackupJobState::Postponed;
    job.error = why.to_owned();
    job.finished_at = now();
}

fn active(state: BackupJobState) -> bool {
    matches!(state, BackupJobState::Queued | BackupJobState::Running)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_check_is_not_there_for_others_and_ends_when_they_come() {
        let jobs = Jobs::default();
        let check = jobs.open("s", BackupJobKind::Check).unwrap();
        assert!(!jobs.busy("s") && jobs.active("s").is_none());
        assert!(jobs.open("s", BackupJobKind::Check).is_none());

        let snapshot = jobs.open("s", BackupJobKind::Snapshot).expect("a backup does not wait for a check");
        jobs.postponed(check.id).await;
        jobs.finish(check.id, &Ok(()));
        let ended = jobs.get(check.id).unwrap();
        assert_eq!((ended.state, ended.error.as_str()), (BackupJobState::Postponed, GAVE_WAY));
        assert_eq!(jobs.active("s").map(|job| job.id), Some(snapshot.id));
        assert!(jobs.open("s", BackupJobKind::Check).is_none(), "a check waits for a backup");
    }
}
