//! Saves of servers as packs run in the background; the page polls them. One runs per server at a time, and the
//! last one stays visible for a few minutes.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use voltrs::prelude::*;

use crate::app::now;

/// How long a finished job stays visible, in seconds.
const KEEP: i64 = 300;
const BUSY: &str = "This server is already being saved as a pack.";

#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum CaptureState {
    /// Looking up which mods are on the web.
    Gathering,
    /// The machine puts the other files together.
    Packing,
    /// They come over to this instance.
    Copying,
    Done,
    Failed,
}

#[model]
#[derive(Clone, Debug)]
pub struct CaptureJob {
    pub state: CaptureState,
    /// Why it failed, or what the finished pack lacks.
    pub message: String,
    /// The finished pack, as a project of the source `file`.
    pub pack: Option<String>,
}

#[derive(Default)]
pub struct Captures(Mutex<HashMap<String, (CaptureJob, i64)>>);

impl Captures {
    pub fn open(&self, server_id: &str) -> Result<()> {
        let mut jobs = self.lock();
        if jobs.get(server_id).is_some_and(|(_, ended)| *ended == 0) {
            return Err(Error::conflict(BUSY));
        }
        let job = CaptureJob { state: CaptureState::Gathering, message: String::new(), pack: None };
        jobs.insert(server_id.to_owned(), (job, 0));
        Ok(())
    }

    pub fn stage(&self, server_id: &str, state: CaptureState) {
        if let Some((job, _)) = self.lock().get_mut(server_id) {
            job.state = state;
        }
    }

    /// Ends the job with the pack and what it lacks, or with the error.
    pub fn finish(&self, server_id: &str, outcome: Result<(String, String)>) {
        let job = match outcome {
            Ok((pack, message)) => CaptureJob { state: CaptureState::Done, message, pack: Some(pack) },
            Err(error) => CaptureJob { state: CaptureState::Failed, message: error.message().to_owned(), pack: None },
        };
        self.lock().insert(server_id.to_owned(), (job, now()));
    }

    pub fn of(&self, server_id: &str) -> Option<CaptureJob> {
        let mut jobs = self.lock();
        jobs.retain(|_, (_, ended)| *ended == 0 || now() - *ended < KEEP);
        jobs.get(server_id).map(|(job, _)| job.clone())
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<String, (CaptureJob, i64)>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
