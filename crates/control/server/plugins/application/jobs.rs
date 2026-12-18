//! Installs run as background jobs; the page polls their progress. Jobs live in memory and are forgotten
//! a few minutes after they end.

use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use voltrs::prelude::*;

use crate::app::now;

/// How long a finished job stays visible, in seconds.
const KEEP_FINISHED: i64 = 300;

#[model]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum JobState {
    Running,
    Done,
    Failed,
}

/// One install and its progress.
#[model]
#[derive(Clone, Debug)]
pub struct PluginJob {
    pub id: u64,
    pub server_id: String,
    /// The project as it was asked for: an id or a slug.
    pub project: String,
    /// The project's name once it is known; the requested id or slug until then.
    pub title: String,
    /// From 0 to 100.
    pub progress: u8,
    /// What happens now, or how it ended.
    pub message: String,
    pub state: JobState,
    /// Unix seconds; 0 while it runs.
    pub finished_at: i64,
}

#[derive(Default)]
pub struct Jobs {
    next: AtomicU64,
    jobs: Mutex<HashMap<u64, PluginJob>>,
}

impl Jobs {
    pub fn open(&self, server_id: &str, project: &str) -> PluginJob {
        let job = PluginJob {
            id: self.next.fetch_add(1, Ordering::Relaxed) + 1,
            server_id: server_id.to_owned(),
            project: project.to_owned(),
            title: project.to_owned(),
            progress: 5,
            message: "Queued".into(),
            state: JobState::Running,
            finished_at: 0,
        };
        self.lock().insert(job.id, job.clone());
        job
    }

    pub fn progress(&self, id: u64, progress: u8, message: impl Into<String>) {
        if let Some(job) = self.lock().get_mut(&id) {
            job.progress = progress.min(99);
            job.message = message.into();
        }
    }

    pub fn titled(&self, id: u64, title: &str) {
        if let Some(job) = self.lock().get_mut(&id) {
            job.title = title.to_owned();
        }
    }

    pub fn finish(&self, id: u64, outcome: Result<String>) {
        if let Some(job) = self.lock().get_mut(&id) {
            job.finished_at = now();
            match outcome {
                Ok(message) => {
                    job.progress = 100;
                    job.state = JobState::Done;
                    job.message = message;
                }
                Err(error) => {
                    job.state = JobState::Failed;
                    job.message = error.message().to_owned();
                }
            }
        }
    }

    /// The server's jobs, oldest first; long-finished ones are dropped on the way.
    pub fn of_server(&self, server_id: &str) -> Vec<PluginJob> {
        let cutoff = now() - KEEP_FINISHED;
        let mut jobs = self.lock();
        jobs.retain(|_, job| job.state == JobState::Running || job.finished_at > cutoff);
        let mut found: Vec<PluginJob> = jobs.values().filter(|job| job.server_id == server_id).cloned().collect();
        found.sort_by_key(|job| job.id);
        found
    }

    /// Whether the project is being installed on the server.
    pub fn running(&self, server_id: &str, project: &str) -> bool {
        self.lock()
            .values()
            .any(|job| job.server_id == server_id && job.project == project && job.state == JobState::Running)
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<u64, PluginJob>> {
        self.jobs.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}
