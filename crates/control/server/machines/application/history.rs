//! Turns heartbeats into usage history: each machine has an open period per tier that collects
//! samples and is saved when the next period starts or the agent disconnects.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use voltrs::prelude::*;

use crate::machines::domain::{HistoryPoint, Sample, SampleRepository, Tier};

/// The spans the console offers, with the tier they read and the width of one plotted point.
#[model]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum HistoryRange {
    #[serde(rename = "1h")]
    Hour,
    #[serde(rename = "6h")]
    SixHours,
    #[default]
    #[serde(rename = "24h")]
    Day,
    #[serde(rename = "7d")]
    Week,
    #[serde(rename = "30d")]
    Month,
}

impl HistoryRange {
    /// `"7d"` and the other values the console sends; the default for anything else.
    pub fn parse(value: Option<&str>) -> Self {
        match value {
            Some("1h") => Self::Hour,
            Some("6h") => Self::SixHours,
            Some("7d") => Self::Week,
            Some("30d") => Self::Month,
            _ => Self::Day,
        }
    }

    /// (tier, span in seconds, seconds per plotted point): a few hundred points at most.
    fn plan(self) -> (Tier, i64, i64) {
        match self {
            Self::Hour => (Tier::Minute, 3600, 60),
            Self::SixHours => (Tier::Minute, 6 * 3600, 120),
            Self::Day => (Tier::Minute, 24 * 3600, 300),
            Self::Week => (Tier::HalfHour, 7 * 24 * 3600, 3600),
            Self::Month => (Tier::HalfHour, 30 * 24 * 3600, 3 * 3600),
        }
    }
}

#[derive(Clone, Copy)]
struct Period {
    start: i64,
    cpu_sum: f64,
    cpu_peak: f32,
    memory_sum: f64,
    memory_peak: u64,
    disk_used: u64,
    count: u32,
}

impl Period {
    fn new(start: i64) -> Self {
        Self { start, cpu_sum: 0.0, cpu_peak: 0.0, memory_sum: 0.0, memory_peak: 0, disk_used: 0, count: 0 }
    }

    fn add(&mut self, sample: Sample) {
        self.cpu_sum += f64::from(sample.cpu);
        self.cpu_peak = self.cpu_peak.max(sample.cpu);
        self.memory_sum += sample.memory_used as f64;
        self.memory_peak = self.memory_peak.max(sample.memory_used);
        self.disk_used = sample.disk_used;
        self.count += 1;
    }

    fn point(&self) -> HistoryPoint {
        let count = f64::from(self.count.max(1));
        HistoryPoint {
            at: self.start,
            cpu: (self.cpu_sum / count) as f32,
            cpu_peak: self.cpu_peak,
            memory_used: (self.memory_sum / count) as u64,
            memory_peak: self.memory_peak,
            disk_used: self.disk_used,
        }
    }
}

pub struct History {
    samples: Arc<dyn SampleRepository>,
    open: Mutex<HashMap<(String, Tier), Period>>,
}

impl History {
    pub fn new(samples: Arc<dyn SampleRepository>) -> Self {
        Self { samples, open: Mutex::default() }
    }

    /// Adds a heartbeat's sample and saves the periods it closed.
    pub async fn record(&self, machine_id: &str, at: i64, sample: Sample) -> Result<()> {
        let mut closed = Vec::new();
        {
            let mut open = self.lock();
            for tier in Tier::ALL {
                let start = at - at.rem_euclid(tier.seconds());
                let period = open.entry((machine_id.to_owned(), tier)).or_insert_with(|| Period::new(start));
                if period.start != start {
                    closed.push((tier, period.point()));
                    *period = Period::new(start);
                }
                period.add(sample);
            }
        }
        self.save_all(machine_id, closed).await
    }

    /// Saves every point, so one failed write does not drop the rest; returns the first error.
    async fn save_all(&self, machine_id: &str, points: Vec<(Tier, HistoryPoint)>) -> Result<()> {
        let mut first = Ok(());
        for (tier, point) in points {
            let saved = self.samples.save(machine_id, tier, &point).await;
            if first.is_ok() {
                first = saved;
            }
        }
        first
    }

    /// Saves the open periods of a machine whose agent disconnected. They stay open, so a quick
    /// reconnect keeps adding to the same periods and saves them again.
    pub async fn flush(&self, machine_id: &str) -> Result<()> {
        let open: Vec<(Tier, HistoryPoint)> = self
            .lock()
            .iter()
            .filter(|((id, _), period)| id == machine_id && period.count > 0)
            .map(|((_, tier), period)| (*tier, period.point()))
            .collect();
        self.save_all(machine_id, open).await
    }

    /// Drops everything recorded about a removed machine.
    pub async fn forget(&self, machine_id: &str) -> Result<()> {
        self.lock().retain(|(id, _), _| id != machine_id);
        self.samples.delete_machine(machine_id).await
    }

    /// Deletes points older than their tier keeps them.
    pub async fn prune(&self, now: i64) -> Result<()> {
        for tier in Tier::ALL {
            self.samples.prune(tier, now - tier.retention()).await?;
        }
        Ok(())
    }

    /// The machine's history over `range`, merged into points of the range's width.
    pub async fn read(&self, machine_id: &str, range: HistoryRange, now: i64) -> Result<Vec<HistoryPoint>> {
        let (tier, span, step) = range.plan();
        let points = self.samples.range(machine_id, tier, now - span).await?;
        Ok(merge(&points, step))
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<(String, Tier), Period>> {
        self.open.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

/// Merges sorted points into points `step` seconds wide: averages of averages, peaks of peaks.
fn merge(points: &[HistoryPoint], step: i64) -> Vec<HistoryPoint> {
    let mut merged: Vec<(HistoryPoint, u32)> = Vec::new();
    for point in points {
        let start = point.at - point.at.rem_euclid(step);
        match merged.last_mut() {
            Some((into, count)) if into.at == start => {
                *count += 1;
                let n = *count as f32;
                into.cpu += (point.cpu - into.cpu) / n;
                into.memory_used = (into.memory_used as f64
                    + (point.memory_used as f64 - into.memory_used as f64) / f64::from(*count))
                    as u64;
                into.cpu_peak = into.cpu_peak.max(point.cpu_peak);
                into.memory_peak = into.memory_peak.max(point.memory_peak);
                into.disk_used = point.disk_used;
            }
            _ => merged.push((HistoryPoint { at: start, ..*point }, 1)),
        }
    }
    merged.into_iter().map(|(point, _)| point).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merged_points_average_values_and_keep_peaks() {
        let point = |at, cpu, peak| HistoryPoint { at, cpu, cpu_peak: peak, ..HistoryPoint::default() };
        let merged = merge(&[point(0, 0.2, 0.5), point(60, 0.4, 0.9), point(300, 0.1, 0.1)], 300);
        assert_eq!(merged.len(), 2);
        assert!((merged[0].cpu - 0.3).abs() < 1e-6);
        assert_eq!(merged[0].cpu_peak, 0.9);
        assert_eq!(merged[1].at, 300);
    }
}
