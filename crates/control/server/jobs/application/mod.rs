//! Keeps a record of every job in progress, so that the next run of Demand finishes what this one could not.

mod resume;

use std::future::Future;
use std::sync::{Arc, OnceLock};

use voltrs::{AppHandle, Result, log};

use crate::jobs::domain::{Job, JobKind, JobRepository};

/// Everything that ends in a running server.
const STARTS: [JobKind; 4] = [JobKind::Restart, JobKind::Swap, JobKind::Wake, JobKind::Knock];

pub struct JobService {
    jobs: Arc<dyn JobRepository>,
    app: OnceLock<AppHandle>,
}

impl JobService {
    pub fn new(jobs: Arc<dyn JobRepository>) -> Self {
        Self { jobs, app: OnceLock::new() }
    }

    /// Reads what the last run left, before this one adds anything, and finishes it in the background.
    pub async fn attach(&self, app: AppHandle) -> Result<()> {
        let _ = self.app.set(app.clone());
        let left = self.jobs.all().await?;
        if !left.is_empty() {
            tokio::spawn(resume::resume(app, left));
        }
        Ok(())
    }

    /// Does `work` with a record of it, which is gone once it ends, well or not.
    pub async fn keep<T>(&self, job: Job, work: impl Future<Output = T>) -> T {
        self.begin(&job).await;
        let outcome = work.await;
        self.end(&job.id).await;
        outcome
    }

    /// Records a job. Without a record it still runs, only a restart of Demand loses it.
    pub async fn begin(&self, job: &Job) {
        if let Err(error) = self.jobs.put(job).await {
            log::warn(&format!("server {}: its {} is not recorded: {}", job.server_id, job.kind.as_str(), error));
        }
    }

    pub async fn end(&self, id: &str) {
        // Agents are cut off while Demand stops, which fails jobs that have not really ended.
        if self.app.get().is_some_and(AppHandle::is_stopping) {
            return;
        }
        self.log_failure(self.jobs.delete(id).await);
    }

    /// Someone decided about the server: no start recorded earlier is made up for.
    pub async fn decided(&self, server_id: &str) {
        self.log_failure(self.jobs.delete_of(server_id, &STARTS).await);
    }

    /// Drops the records of a deleted server.
    pub async fn forget(&self, server_id: &str) {
        self.decided(server_id).await;
        self.log_failure(self.jobs.delete_of(server_id, &[JobKind::Backup, JobKind::Release]).await);
    }

    fn log_failure(&self, outcome: Result<()>) {
        if let Err(error) = outcome {
            log::warn(&format!("the record of a finished job stays: {}", error.message()));
        }
    }
}
