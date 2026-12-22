//! Long changes to saves run as background jobs; the page polls them. One runs per server at a time, and the
//! last one stays visible for a few minutes.

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

use voltrs::prelude::*;

use crate::app::now;

/// How long a finished job stays visible, in seconds.
const KEEP_FINISHED: i64 = 300;

#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum SaveJobKind {
    Switch,
    Duplicate,
    Import,
    /// A map from the catalogue.
    Map,
}

/// What a job does now.
#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum SaveStage {
    Stopping,
    /// A backup taken at the stop has to end first.
    Backup,
    Downloading,
    Unpacking,
    Copying,
    Moving,
    Starting,
}

#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum SaveJobState {
    Running,
    Done,
    Failed,
}

#[model]
#[derive(Clone, Debug)]
pub struct SaveJob {
    pub id: String,
    pub kind: SaveJobKind,
    /// The save's name; empty for one that has none yet.
    pub name: String,
    pub stage: SaveStage,
    pub state: SaveJobState,
    /// Why it failed; for a finished switch, why the server did not start again.
    pub message: String,
    /// The catalogue's id of the map, for its card.
    pub project: Option<String>,
}

#[derive(Default)]
pub struct Jobs(Mutex<HashMap<String, (SaveJob, i64)>>);

impl Jobs {
    pub fn open(&self, server_id: &str, kind: SaveJobKind, name: &str, stage: SaveStage) -> SaveJob {
        let job = SaveJob {
            id: uuid::Uuid::now_v7().simple().to_string(),
            kind,
            name: name.to_owned(),
            stage,
            state: SaveJobState::Running,
            message: String::new(),
            project: None,
        };
        self.lock().insert(server_id.to_owned(), (job.clone(), 0));
        job
    }

    pub fn change(&self, server_id: &str, change: impl FnOnce(&mut SaveJob)) {
        if let Some((job, _)) = self.lock().get_mut(server_id) {
            change(job);
        }
    }

    pub fn stage(&self, server_id: &str, stage: SaveStage) {
        self.change(server_id, |job| job.stage = stage);
    }

    /// Ends the job: with what is left to say after a success, or with the error.
    pub fn finish(&self, server_id: &str, outcome: Result<String>) {
        if let Some((job, ended)) = self.lock().get_mut(server_id) {
            *ended = now();
            (job.state, job.message) = match outcome {
                Ok(message) => (SaveJobState::Done, message),
                Err(error) => (SaveJobState::Failed, error.message().to_owned()),
            };
        }
    }

    pub fn of(&self, server_id: &str) -> Option<SaveJob> {
        let mut jobs = self.lock();
        jobs.retain(|_, (_, ended)| *ended == 0 || now() - *ended < KEEP_FINISHED);
        jobs.get(server_id).map(|(job, _)| job.clone())
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<String, (SaveJob, i64)>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
