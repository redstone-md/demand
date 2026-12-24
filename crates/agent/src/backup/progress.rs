//! Progress of a rustic operation, turned into `BackupProgress` updates a few times a second at most.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use demand_protocol::v1::{BackupProgress, backup_update};
use rustic_core::{Progress, ProgressBars, ProgressType, RusticProgress};

/// Where updates go: the worker writes them to its parent, tests collect them.
pub type Emit = Arc<dyn Fn(backup_update::Body) + Send + Sync>;

const EVERY: Duration = Duration::from_millis(500);

/// Shared by every progress rustic starts; `stage` names what Demand is doing, since rustic's own titles change
/// between versions.
#[derive(Clone)]
pub struct Reporter {
    emit: Emit,
    stage: Arc<Mutex<String>>,
}

impl std::fmt::Debug for Reporter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Reporter").finish_non_exhaustive()
    }
}

impl Reporter {
    pub fn new(emit: Emit) -> Self {
        Self { emit, stage: Arc::default() }
    }

    /// Starts a stage and reports it at 0 %.
    pub fn stage(&self, stage: &str) {
        *self.stage.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = stage.to_owned();
        self.send(0, 0);
    }

    pub(super) fn send(&self, done: u64, total: u64) {
        let stage = self.stage.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
        let percent = (done.min(total) * 100).checked_div(total).unwrap_or(0) as u32;
        let progress = BackupProgress { stage, percent, bytes_done: done, bytes_total: total };
        (self.emit)(backup_update::Body::Progress(progress));
    }
}

impl ProgressBars for Reporter {
    fn progress(&self, progress_type: ProgressType, _prefix: &str) -> Progress {
        match progress_type {
            ProgressType::Bytes => Progress::new(Bytes {
                reporter: self.clone(),
                total: AtomicU64::new(0),
                done: AtomicU64::new(0),
                last: Mutex::new(Instant::now()),
            }),
            ProgressType::Spinner | ProgressType::Counter => Progress::hidden(),
        }
    }
}

/// A progress that counts bytes, the only kind worth showing: backup and restore.
#[derive(Debug)]
struct Bytes {
    reporter: Reporter,
    total: AtomicU64,
    done: AtomicU64,
    last: Mutex<Instant>,
}

impl RusticProgress for Bytes {
    fn is_hidden(&self) -> bool {
        false
    }

    fn set_length(&self, len: u64) {
        self.total.store(len, Ordering::Relaxed);
    }

    fn set_title(&self, _title: &str) {}

    fn inc(&self, inc: u64) {
        let done = self.done.fetch_add(inc, Ordering::Relaxed) + inc;
        let mut last = self.last.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if last.elapsed() >= EVERY {
            *last = Instant::now();
            self.reporter.send(done, self.total.load(Ordering::Relaxed));
        }
    }

    fn finish(&self) {
        let total = self.total.load(Ordering::Relaxed);
        self.reporter.send(total.max(self.done.load(Ordering::Relaxed)), total);
    }
}
