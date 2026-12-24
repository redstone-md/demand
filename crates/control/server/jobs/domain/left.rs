//! What is still worth doing of the jobs a restart of Demand cut short.

use std::collections::BTreeMap;

use super::{Job, JobKind};

/// A start older than this is not made up for: whoever wanted it is gone.
const START_FOR_MS: i64 = 60 * 60_000;
/// A player waits less; as long as a knock is remembered without a restart.
const KNOCK_FOR_MS: i64 = 15 * 60_000;

/// What is left to do for one server, in this order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Left {
    pub backup: Option<Job>,
    pub release: Option<Job>,
    pub start: Option<Job>,
}

/// Sorts `jobs`, oldest first, by server. Of several starts of one server the last one counts.
pub fn left_over(jobs: Vec<Job>, now: i64) -> BTreeMap<String, Left> {
    let mut servers: BTreeMap<String, Left> = BTreeMap::new();
    for job in jobs {
        let age = now - job.made_at;
        let late = match job.kind {
            JobKind::Knock => age > KNOCK_FOR_MS,
            kind => kind.starts() && age > START_FOR_MS,
        };
        if late {
            continue;
        }
        let left = servers.entry(job.server_id.clone()).or_default();
        match job.kind {
            JobKind::Backup => left.backup = Some(job),
            JobKind::Release => left.release = Some(job),
            _ => left.start = Some(job),
        }
    }
    for left in servers.values_mut() {
        // Someone wants the server up: its machine is needed. A knock waits for the release instead.
        if left.start.as_ref().is_some_and(|start| start.kind != JobKind::Knock) {
            left.release = None;
        }
        // A release takes a backup of its own.
        if left.release.is_some() {
            left.backup = None;
        }
    }
    servers
}

#[cfg(test)]
mod tests {
    use super::*;

    fn job(kind: JobKind, made_at: i64) -> Job {
        Job { made_at, ..Job::new(kind, "a") }
    }

    #[test]
    fn a_wanted_server_keeps_its_machine_and_a_knock_waits_for_the_release() {
        let left = left_over(vec![job(JobKind::Release, 0), job(JobKind::Backup, 1), job(JobKind::Wake, 2)], 3);
        assert!(left["a"].release.is_none() && left["a"].backup.is_some() && left["a"].start.is_some());

        let left = left_over(vec![job(JobKind::Release, 0), job(JobKind::Backup, 1), job(JobKind::Knock, 2)], 3);
        assert!(left["a"].release.is_some() && left["a"].backup.is_none() && left["a"].start.is_some());
    }

    #[test]
    fn a_start_nobody_waits_for_any_more_is_dropped_but_a_release_is_not() {
        let now = 2 * START_FOR_MS;
        let left = left_over(vec![job(JobKind::Restart, 0), job(JobKind::Release, 0)], now);
        assert!(left["a"].start.is_none() && left["a"].release.is_some());
        assert!(left_over(vec![job(JobKind::Knock, now - KNOCK_FOR_MS - 1)], now).is_empty());
    }
}
