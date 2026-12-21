//! The latest wake or release of each server, with timed stages, kept in memory for the server page and
//! the bridge's "starting" estimate. A restart of the control plane forgets it.

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

use crate::app::now_ms;
use crate::lifecycle::domain::{Activity, Cycle, DEFAULT_WAKE_MS, Stage};

#[derive(Default)]
pub struct Journal {
    runs: Mutex<HashMap<String, Activity>>,
    /// What the last successful wake of each server took, in milliseconds.
    wakes: Mutex<HashMap<String, i64>>,
}

impl Journal {
    pub fn begin(&self, server_id: &str, cycle: Cycle) {
        lock(&self.runs).insert(server_id.to_owned(), Activity::new(cycle, now_ms()));
    }

    pub fn enter(&self, server_id: &str, stage: Stage) {
        if let Some(run) = lock(&self.runs).get_mut(server_id) {
            run.enter(stage, now_ms());
        }
    }

    pub fn finish(&self, server_id: &str, error: Option<String>) {
        let mut runs = lock(&self.runs);
        let Some(run) = runs.get_mut(server_id) else { return };
        run.finish(now_ms(), error);
        if let Some(took) = run.wake_ms() {
            lock(&self.wakes).insert(server_id.to_owned(), took);
        }
    }

    pub fn get(&self, server_id: &str) -> Option<Activity> {
        lock(&self.runs).get(server_id).cloned()
    }

    /// How long a wake in flight has run and how long the server's last one took, in milliseconds; for a
    /// server that would need one, 0 and the same. `None` when no wake runs and none is expected.
    pub fn wake_times(&self, server_id: &str, expected: bool) -> Option<(i64, i64)> {
        let typical = lock(&self.wakes).get(server_id).copied().unwrap_or(DEFAULT_WAKE_MS);
        match lock(&self.runs).get(server_id) {
            Some(run) if run.cycle == Cycle::Wake && run.finished_at.is_none() => {
                Some((now_ms() - run.started_at, typical))
            }
            _ => expected.then_some((0, typical)),
        }
    }
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
