//! Snapshot and restore jobs, run one at a time per server; the Backups tab polls their progress. Jobs live
//! in memory and are forgotten a few minutes after they end.

use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use demand_protocol::v1::BackupProgress;
use voltrs::prelude::*;

use crate::app::now;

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
}

#[model]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum BackupJobState {
    Queued,
    Running,
    Done,
    Failed,
}

#[model]
#[derive(Clone, Debug)]
pub struct BackupJob {
    pub id: u64,
    pub server_id: String,
    pub kind: BackupJobKind,
    pub state: BackupJobState,
    /// What the agent does now: scan, backup, verify, forget, prepare, restore, delete.
    pub stage: String,
    /// From 0 to 100, within the stage.
    pub percent: u8,
    pub bytes_done: u64,
    pub bytes_total: u64,
    /// Why it failed; empty otherwise.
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
}

impl Jobs {
    /// Queues a job, unless one of the server waits or runs.
    pub fn open(&self, server_id: &str, kind: BackupJobKind) -> Option<BackupJob> {
        let mut jobs = self.lock();
        if jobs.values().any(|job| job.server_id == server_id && active(job.state)) {
            return None;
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
        if let Some(job) = self.lock().get_mut(&id) {
            job.state = BackupJobState::Running;
            job.stage = progress.stage;
            job.percent = progress.percent.min(100) as u8;
            job.bytes_done = progress.bytes_done;
            job.bytes_total = progress.bytes_total;
        }
    }

    pub fn finish(&self, id: u64, outcome: &Result<()>) {
        if let Some(job) = self.lock().get_mut(&id) {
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

    /// The job of the server that waits or runs, if any.
    pub fn active(&self, server_id: &str) -> Option<BackupJob> {
        self.lock().values().find(|job| job.server_id == server_id && active(job.state)).cloned()
    }

    /// Whether a job of the server waits or runs.
    pub fn busy(&self, server_id: &str) -> bool {
        self.lock().values().any(|job| job.server_id == server_id && active(job.state))
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<u64, BackupJob>> {
        self.jobs.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

fn active(state: BackupJobState) -> bool {
    matches!(state, BackupJobState::Queued | BackupJobState::Running)
}
