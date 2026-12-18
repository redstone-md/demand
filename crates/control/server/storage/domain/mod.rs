//! Storage: where an owner keeps server snapshots, and each server's backup settings.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use voltrs::prelude::*;

use crate::machines::domain::RunPhase;

/// Snapshots kept per server when the owner does not choose.
pub const DEFAULT_KEEP: u32 = 10;

/// A kind of storage. Google Drive, Dropbox, OneDrive and SFTP come later as further kinds.
#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum StorageKind {
    /// Amazon S3 or an S3-compatible service: R2, B2, MinIO, Wasabi, Yandex Object Storage.
    S3,
    /// A folder on the machine that runs the server, such as a mounted NAS share.
    Local,
}

impl StorageKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::S3 => "s3",
            Self::Local => "local",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "s3" => Some(Self::S3),
            "local" => Some(Self::Local),
            _ => None,
        }
    }
}

/// The public settings of a target, stored as JSON; each kind reads its own fields.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TargetSettings {
    pub endpoint: String,
    pub region: String,
    pub bucket: String,
    /// The folder in the bucket that holds one repository per server.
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

/// Whether a server whose phase went from `before` to `after` was stopped with its data intact and its
/// settings ask for a snapshot then. A crash leaves `Failed`; its files may be half written.
pub fn snapshot_after_stop(policy: Option<&BackupPolicy>, before: RunPhase, after: RunPhase) -> bool {
    let stopped =
        after == RunPhase::Offline && matches!(before, RunPhase::Starting | RunPhase::Online | RunPhase::Stopping);
    stopped && policy.is_some_and(|policy| policy.after_stop && policy.target_id.is_some())
}

#[async_trait]
pub trait TargetRepository: Send + Sync {
    async fn insert(&self, target: &StorageTarget) -> Result<()>;
    async fn get(&self, id: &str) -> Result<Option<StorageTarget>>;
    /// An owner's targets, by name.
    async fn list(&self, owner_id: &str) -> Result<Vec<StorageTarget>>;
    async fn delete(&self, id: &str) -> Result<()>;
}

#[async_trait]
pub trait PolicyRepository: Send + Sync {
    async fn get(&self, server_id: &str) -> Result<Option<BackupPolicy>>;
    /// Inserts or replaces the server's settings.
    async fn save(&self, policy: &BackupPolicy) -> Result<()>;
    /// How many servers back up to the target.
    async fn count_using(&self, target_id: &str) -> Result<u64>;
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
    fn a_snapshot_follows_a_clean_stop_when_the_server_backs_up_after_stops() {
        let on = policy(Some("t"), true);
        assert!(snapshot_after_stop(Some(&on), RunPhase::Stopping, RunPhase::Offline));
        assert!(snapshot_after_stop(Some(&on), RunPhase::Online, RunPhase::Offline));
        assert!(!snapshot_after_stop(Some(&on), RunPhase::Online, RunPhase::Failed));
        assert!(!snapshot_after_stop(Some(&on), RunPhase::Installing, RunPhase::Offline));
        assert!(!snapshot_after_stop(Some(&policy(Some("t"), false)), RunPhase::Stopping, RunPhase::Offline));
        assert!(!snapshot_after_stop(Some(&policy(None, true)), RunPhase::Stopping, RunPhase::Offline));
        assert!(!snapshot_after_stop(None, RunPhase::Stopping, RunPhase::Offline));
    }
}
