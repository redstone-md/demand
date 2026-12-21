//! The on-demand cycle as the owner follows it: a wake places the server, creates its machine, restores
//! the latest backup and starts it; a release stops it, backs it up and gives the machine back. Each run
//! is a list of timed stages.

use voltrs::prelude::*;

/// What a wake takes before one was measured: creating a cloud machine, its first boot and a restore.
pub const DEFAULT_WAKE_MS: i64 = 5 * 60_000;
const MINUTE_MS: i64 = 60_000;

#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Cycle {
    Wake,
    Release,
}

#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    /// Choosing an own machine or creating a cloud one, and waiting for its agent.
    CreatingMachine,
    RestoringBackup,
    Installing,
    Starting,
    Online,
    Stopping,
    BackingUp,
    DeletingMachine,
    /// On an own machine, which is never deleted: the server's files go, the machine stays.
    FreeingSlot,
    Released,
}

impl Stage {
    /// The stage in the console's own words.
    pub fn label(self) -> &'static str {
        match self {
            Self::CreatingMachine => "preparing the machine",
            Self::RestoringBackup => "restoring the backup",
            Self::Installing => "installing",
            Self::Starting => "starting",
            Self::Online => "online",
            Self::Stopping => "stopping",
            Self::BackingUp => "backing up",
            Self::DeletingMachine => "deleting the machine and its disk",
            Self::FreeingSlot => "freeing its place on your machine",
            Self::Released => "released",
        }
    }
}

/// One stage of a run; times are Unix milliseconds.
#[model]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StageTime {
    pub stage: Stage,
    pub started_at: i64,
    pub ended_at: Option<i64>,
}

/// The latest wake or release of a server.
#[model]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Activity {
    pub cycle: Cycle,
    pub started_at: i64,
    pub stages: Vec<StageTime>,
    pub finished_at: Option<i64>,
    /// Why the run stopped; `None` while it runs or after it succeeded.
    pub error: Option<String>,
}

impl Activity {
    pub fn new(cycle: Cycle, now: i64) -> Self {
        Self { cycle, started_at: now, stages: Vec::new(), finished_at: None, error: None }
    }

    /// Ends the current stage and starts `stage`.
    pub fn enter(&mut self, stage: Stage, now: i64) {
        self.close(now);
        self.stages.push(StageTime { stage, started_at: now, ended_at: None });
    }

    pub fn finish(&mut self, now: i64, error: Option<String>) {
        self.close(now);
        self.finished_at = Some(now);
        self.error = error;
    }

    /// How long a wake took to bring the server online; `None` for other runs.
    pub fn wake_ms(&self) -> Option<i64> {
        let online = self.stages.iter().find(|time| time.stage == Stage::Online)?;
        (self.cycle == Cycle::Wake).then(|| online.started_at - self.started_at)
    }

    fn close(&mut self, now: i64) {
        if let Some(last) = self.stages.last_mut().filter(|last| last.ended_at.is_none()) {
            last.ended_at = Some(now);
        }
    }
}

/// About how many whole minutes are left of a wake that started at `started_at`, given what the last wake
/// of the server took; at least one.
pub fn minutes_left(started_at: i64, typical_ms: Option<i64>, now: i64) -> u32 {
    let left = typical_ms.unwrap_or(DEFAULT_WAKE_MS) - (now - started_at);
    u32::try_from((left + MINUTE_MS - 1) / MINUTE_MS).unwrap_or(0).max(1)
}
