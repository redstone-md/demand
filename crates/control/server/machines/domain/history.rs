//! Usage history of a machine, kept at two resolutions so a month of it stays small.

use async_trait::async_trait;
use voltrs::prelude::*;

/// A resolution of the history: how long one point covers and how long points are kept.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Tier {
    /// One point a minute, kept a day.
    Minute,
    /// One point every half hour, kept 31 days.
    HalfHour,
}

impl Tier {
    pub const ALL: [Tier; 2] = [Tier::Minute, Tier::HalfHour];

    pub fn seconds(self) -> i64 {
        match self {
            Tier::Minute => 60,
            Tier::HalfHour => 30 * 60,
        }
    }

    pub fn retention(self) -> i64 {
        match self {
            Tier::Minute => 24 * 3600,
            Tier::HalfHour => 31 * 24 * 3600,
        }
    }

    /// The value stored in the `tier` column.
    pub fn code(self) -> i16 {
        match self {
            Tier::Minute => 1,
            Tier::HalfHour => 2,
        }
    }
}

/// What one heartbeat measured.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sample {
    /// Share of all CPUs, 0 to 1.
    pub cpu: f32,
    pub memory_used: u64,
    pub disk_used: u64,
}

/// Averages and peaks of the samples in one period.
#[model]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HistoryPoint {
    /// Unix seconds when the period starts.
    pub at: i64,
    pub cpu: f32,
    pub cpu_peak: f32,
    pub memory_used: u64,
    pub memory_peak: u64,
    /// The last value of the period: disk use changes slowly.
    pub disk_used: u64,
}

#[async_trait]
pub trait SampleRepository: Send + Sync {
    /// Stores the point of a period, replacing an earlier write of the same period.
    async fn save(&self, machine_id: &str, tier: Tier, point: &HistoryPoint) -> Result<()>;
    /// Points of a machine from `since`, oldest first.
    async fn range(&self, machine_id: &str, tier: Tier, since: i64) -> Result<Vec<HistoryPoint>>;
    /// Deletes points of `tier` that start before `before`.
    async fn prune(&self, tier: Tier, before: i64) -> Result<()>;
    async fn delete_machine(&self, machine_id: &str) -> Result<()>;
}
