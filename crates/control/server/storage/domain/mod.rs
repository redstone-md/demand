//! Storage: where an owner keeps server snapshots, and each server's backup settings.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use voltrs::Result;

use crate::machines::domain::RunPhase;

mod check;
mod kind;
mod space;

pub use check::{BackupCheck, CheckProblem, CheckRepository, due};
pub use kind::StorageKind;
pub use space::{Space, UsageRepository};

/// Snapshots kept per server when the owner does not choose.
pub const DEFAULT_KEEP: u32 = 10;

/// The public settings of a target, stored as JSON; each kind reads its own fields.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TargetSettings {
    pub endpoint: String,
    pub region: String,
    pub bucket: String,
    /// The folder in the bucket or drive that holds one repository per server.
    pub prefix: String,
    pub access_key_id: String,
    /// The local folder that holds one repository per server.
    pub path: String,
}

/// An owner's storage. The secret, such as an S3 secret key, is stored sealed.
#[derive(Clone, Debug)]
pub struct StorageTarget {
    pub id: String,
    pub owner_id: String,
    pub name: String,
    pub kind: StorageKind,
    pub settings: TargetSettings,
    pub sealed_secret: Option<String>,
    pub created_at: i64,
}

/// A server's backup settings. The repository password is generated once and stored sealed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BackupPolicy {
    pub server_id: String,
    pub target_id: Option<String>,
    pub keep_snapshots: u32,
    pub after_stop: bool,
    pub sealed_password: String,
    pub updated_at: i64,
}

/// How a server that is backed up after it ended did so.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AfterStop {
    /// Its data is intact.
    Stopped,
    /// Its files may be half written, so the snapshot is marked and never replaces one of a clean stop.
    Crashed,
}

/// Whether a server whose phase went from `before` to `after` ran, and its settings ask for a snapshot now
/// that it ended. A failed install has nothing worth keeping.
pub fn snapshot_after_stop(policy: Option<&BackupPolicy>, before: RunPhase, after: RunPhase) -> Option<AfterStop> {
    let ran = matches!(before, RunPhase::Starting | RunPhase::Online | RunPhase::Stopping);
    let ended = match after {
        RunPhase::Offline => AfterStop::Stopped,
        RunPhase::Failed => AfterStop::Crashed,
        _ => return None,
    };
    let wanted = policy.is_some_and(|policy| policy.after_stop && policy.target_id.is_some());
    (ran && wanted).then_some(ended)
}

#[async_trait]
pub trait TargetRepository: Send + Sync {
    async fn insert(&self, target: &StorageTarget) -> Result<()>;
    async fn get(&self, id: &str) -> Result<Option<StorageTarget>>;
    /// An owner's targets, by name.
    async fn list(&self, owner_id: &str) -> Result<Vec<StorageTarget>>;
    async fn delete(&self, id: &str) -> Result<()>;
    /// Replaces the sealed secret, such as a refresh token the provider rotated.
    async fn set_secret(&self, id: &str, sealed_secret: &str) -> Result<()>;
}

#[async_trait]
pub trait PolicyRepository: Send + Sync {
    async fn get(&self, server_id: &str) -> Result<Option<BackupPolicy>>;
    /// Inserts or replaces the server's settings.
    async fn save(&self, policy: &BackupPolicy) -> Result<()>;
    /// Whether the latest snapshot holds everything on the server's machine; false for a server never backed up.
    async fn saved(&self, server_id: &str) -> Result<bool>;
    async fn set_saved(&self, server_id: &str, saved: bool) -> Result<()>;
    async fn delete(&self, server_id: &str) -> Result<()>;
    /// How many servers back up to the target.
    async fn count_using(&self, target_id: &str) -> Result<u64>;
    /// The settings of every server that backs up somewhere.
    async fn active(&self) -> Result<Vec<BackupPolicy>>;
    /// The settings of every server that backs up to the target.
    async fn using(&self, target_id: &str) -> Result<Vec<BackupPolicy>>;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn policy(target: Option<&str>, after_stop: bool) -> BackupPolicy {
        BackupPolicy {
            server_id: "s".into(),
            target_id: target.map(str::to_owned),
            keep_snapshots: DEFAULT_KEEP,
            after_stop,
            sealed_password: String::new(),
            updated_at: 0,
        }
    }

    #[test]
    fn a_snapshot_follows_a_stop_or_a_crash_when_the_server_backs_up_after_stops() {
        let on = policy(Some("t"), true);
        let stopped = Some(AfterStop::Stopped);
        assert_eq!(snapshot_after_stop(Some(&on), RunPhase::Stopping, RunPhase::Offline), stopped);
        assert_eq!(snapshot_after_stop(Some(&on), RunPhase::Online, RunPhase::Offline), stopped);
        assert_eq!(snapshot_after_stop(Some(&on), RunPhase::Online, RunPhase::Failed), Some(AfterStop::Crashed));
        assert_eq!(snapshot_after_stop(Some(&on), RunPhase::Installing, RunPhase::Failed), None);
        for off in [Some(&policy(Some("t"), false)), Some(&policy(None, true)), None] {
            assert_eq!(snapshot_after_stop(off, RunPhase::Stopping, RunPhase::Offline), None);
        }
    }
}
