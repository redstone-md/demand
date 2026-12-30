//! What the running servers use, kept for the last minutes with the connection that reported it.

use std::collections::VecDeque;

use demand_protocol::v1::{Feature, ServerUsage as Report};

use super::Live;
use crate::app::now_ms;
use crate::machines::domain::{RunPhase, ServerUsage, UsagePoint};

/// Ten minutes at one measurement every three seconds.
const KEPT: usize = 200;
/// Without a measurement for this long the figures are not current any more: the container engine may not answer.
const STALE_MS: i64 = 15_000;

#[derive(Default)]
pub(super) struct UsageLog {
    points: VecDeque<UsagePoint>,
    memory_limit_bytes: u64,
    disk_bytes: Option<u64>,
}

/// Whether a server in `phase` has a process to measure.
pub(super) fn runs(phase: RunPhase) -> bool {
    matches!(phase, RunPhase::Starting | RunPhase::Online | RunPhase::Stopping)
}

impl Live {
    /// Stores measurements sent on connection `serial`. Those of a server that does not run are dropped, so a late
    /// one does not outlive its server.
    pub fn used(&self, id: &str, serial: u64, reports: Vec<Report>) {
        let mut entries = self.lock();
        let Some(entry) = entries.get_mut(id).filter(|entry| entry.serial == serial) else { return };
        let now = now_ms();
        entry.contact_at = Some(now);
        for report in reports {
            if !entry.servers.get(&report.server_id).is_some_and(|run| runs(run.phase)) {
                continue;
            }
            let log = entry.usage.entry(report.server_id).or_default();
            // The time also marks where a reader stopped, so no two points share one.
            let at = log.points.back().map_or(now, |last| now.max(last.at + 1));
            if log.points.len() == KEPT {
                log.points.pop_front();
            }
            log.points.push_back(UsagePoint {
                at,
                cpus: if report.cpus.is_finite() { report.cpus.max(0.0) } else { 0.0 },
                memory_bytes: report.memory_bytes,
                received: report.received_per_second,
                sent: report.sent_per_second,
                read: report.read_per_second,
                written: report.written_per_second,
            });
            log.memory_limit_bytes = report.memory_limit_bytes;
            log.disk_bytes = report.disk_bytes.or(log.disk_bytes);
        }
    }

    /// What a server on machine `id` used after `after`, the time of the last point the caller has.
    pub fn usage(&self, id: &str, server_id: &str, after: Option<i64>) -> ServerUsage {
        self.usage_at(now_ms(), id, server_id, after)
    }

    fn usage_at(&self, now: i64, id: &str, server_id: &str, after: Option<i64>) -> ServerUsage {
        let entries = self.lock();
        let log = entries.get(id).and_then(|entry| entry.usage.get(server_id));
        let current = |log: &&UsageLog| log.points.back().is_some_and(|last| now - last.at < STALE_MS);
        let Some(log) = log.filter(current) else {
            return ServerUsage { reset: true, ..ServerUsage::default() };
        };
        let after = after.filter(|after| log.points.iter().any(|point| point.at == *after));
        ServerUsage {
            points: log.points.iter().filter(|point| after.is_none_or(|after| point.at > after)).copied().collect(),
            reset: after.is_none(),
            memory_limit_bytes: Some(log.memory_limit_bytes).filter(|limit| *limit > 0),
            disk_bytes: log.disk_bytes,
        }
    }

    /// Whether machine `id` is connected with an agent from before it measured servers.
    pub fn lacks_usage(&self, id: &str) -> bool {
        self.features(id).is_some_and(|features| !features.contains(&Feature::ServerUsage.into()))
    }
}

#[cfg(test)]
mod tests {
    use tokio::sync::mpsc;

    use super::*;
    use crate::machines::domain::{MachineFacts, ServerRun};

    #[test]
    fn keeps_the_last_minutes_of_running_servers_only() {
        let live = Live::default();
        let serial = live.attach("m", 0, &MachineFacts::default(), None, mpsc::channel(1).0).serial;
        let report = |cpus: f32, disk_bytes| {
            live.used("m", serial, vec![Report { server_id: "s".into(), cpus, disk_bytes, ..Report::default() }]);
        };
        let phase = |phase| live.server("m", serial, "s", Some(ServerRun { phase, detail: String::new() }));
        report(1.0, None);
        assert!(live.usage("m", "s", None).points.is_empty(), "the server does not run");

        phase(RunPhase::Online);
        report(1.0, Some(5));
        report(f32::NAN, None);
        let all = live.usage("m", "s", None);
        assert_eq!(all.points.iter().map(|point| point.cpus).collect::<Vec<_>>(), [1.0, 0.0]);
        assert_eq!((all.reset, all.disk_bytes), (true, Some(5)));
        let next = live.usage("m", "s", Some(all.points[0].at));
        assert_eq!((next.reset, next.points.as_slice()), (false, &all.points[1..]));

        for _ in 0..KEPT {
            report(2.0, None);
        }
        let later = live.usage("m", "s", Some(all.points[0].at));
        assert_eq!((later.reset, later.points.len()), (true, KEPT), "the caller's last point is forgotten");
        let last = later.points[KEPT - 1].at;
        let stale = live.usage_at(last + STALE_MS, "m", "s", Some(last));
        assert_eq!((stale.reset, stale.points.len()), (true, 0), "old figures do not pass for current ones");

        phase(RunPhase::Offline);
        assert!(live.usage("m", "s", None).points.is_empty());
    }
}
