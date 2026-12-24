//! Checks of backups: whether a server's newest snapshot was restored on trial, how that ended, and when the next
//! one is due.

use async_trait::async_trait;
use voltrs::Result;
use voltrs::prelude::*;

/// Seconds between checks of one server that go well.
pub const CHECK_EVERY: i64 = 7 * 24 * 3600;

/// Why a snapshot does not restore.
#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum CheckProblem {
    /// The backups, or part of them, are not in the storage any more.
    Missing,
    /// Files in the storage are not what was written.
    Damaged,
    /// The password Demand keeps does not open them.
    Password,
    /// The restored files differ from the snapshot.
    Different,
}

impl CheckProblem {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Missing => "missing",
            Self::Damaged => "damaged",
            Self::Password => "password",
            Self::Different => "different",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        [Self::Missing, Self::Damaged, Self::Password, Self::Different].into_iter().find(|it| it.as_str() == text)
    }
}

/// How the check of one snapshot ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BackupCheck {
    pub server_id: String,
    /// Empty when the backups broke before a snapshot could be found.
    pub snapshot_id: String,
    /// Unix seconds.
    pub checked_at: i64,
    /// `None` when the snapshot restores.
    pub problem: Option<CheckProblem>,
    /// What exactly is wrong, as the agent says it.
    pub detail: String,
}

impl BackupCheck {
    /// Whether this check, the server's last one, found the backups broken and no newer snapshot was taken since.
    /// `newest` is the newest snapshot, when known.
    pub fn unresolved(&self, newest: Option<&str>) -> bool {
        self.problem.is_some()
            && (self.snapshot_id.is_empty() || newest.is_none_or(|newest| newest == self.snapshot_id))
    }
}

/// Whether a server whose last check is `last` may be checked again at `now`. After a failed one that is at once,
/// since only a snapshot taken after it is checked next.
pub fn due(last: Option<&BackupCheck>, now: i64) -> bool {
    last.is_none_or(|last| {
        (last.problem.is_some() && !last.snapshot_id.is_empty()) || now - last.checked_at >= CHECK_EVERY
    })
}

#[async_trait]
pub trait CheckRepository: Send + Sync {
    /// Keeps the check, in place of an earlier one of the same snapshot or of no known snapshot.
    async fn save(&self, check: &BackupCheck) -> Result<()>;
    /// The server's checks, newest first.
    async fn of_server(&self, server_id: &str) -> Result<Vec<BackupCheck>>;
    /// Every server's checks, newest first.
    async fn all(&self) -> Result<Vec<BackupCheck>>;
    /// Drops the checks of snapshots that are not among `snapshots` any more.
    async fn retain(&self, server_id: &str, snapshots: &[String]) -> Result<()>;
    async fn forget(&self, server_id: &str) -> Result<()>;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(snapshot: &str, checked_at: i64, problem: Option<CheckProblem>) -> BackupCheck {
        BackupCheck { server_id: "s".into(), snapshot_id: snapshot.into(), checked_at, problem, detail: String::new() }
    }

    #[test]
    fn a_server_is_checked_weekly_and_at_once_after_a_failure() {
        let now = 10 * CHECK_EVERY;
        assert!(due(None, now));
        assert!(!due(Some(&check("a", now - CHECK_EVERY + 1, None)), now));
        assert!(due(Some(&check("a", now - CHECK_EVERY, None)), now));
        assert!(due(Some(&check("a", now, Some(CheckProblem::Damaged))), now));
        assert!(!due(Some(&check("", now, Some(CheckProblem::Password))), now), "nothing tells a new snapshot apart");
    }

    #[test]
    fn a_newer_snapshot_answers_a_failed_check() {
        let failed = check("a", 0, Some(CheckProblem::Missing));
        assert!(failed.unresolved(Some("a")) && failed.unresolved(None));
        assert!(!failed.unresolved(Some("b")));
        assert!(!check("a", 0, None).unresolved(Some("a")));
    }
}
