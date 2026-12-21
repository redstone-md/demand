//! What the storage pages show of targets and backup settings; secrets never leave the server.

use voltrs::prelude::*;

use crate::storage::application::TargetSpace;
use crate::storage::domain::{BackupPolicy, DEFAULT_KEEP, StorageKind, StorageTarget};

#[model]
pub struct TargetView {
    pub id: String,
    pub name: String,
    pub kind: StorageKind,
    /// Where the snapshots go: `bucket/prefix` and the endpoint, the folder, or the folder in the drive.
    pub location: String,
    pub endpoint: String,
    /// Unix seconds.
    pub created_at: i64,
    /// Read by the Storage page, and by the Backups tab for the storage in use; left out elsewhere.
    pub space: Option<TargetSpace>,
    /// The owner's name when the target is shared with the viewer; `None` on their own.
    pub owner: Option<String>,
}

impl TargetView {
    pub fn owned_by(self, owner: Option<String>) -> Self {
        Self { owner, ..self }
    }

    pub fn new(target: StorageTarget, space: Option<TargetSpace>) -> Self {
        let settings = target.settings;
        let location = match target.kind {
            StorageKind::S3 if settings.prefix.is_empty() => settings.bucket,
            StorageKind::S3 => format!("{}/{}", settings.bucket, settings.prefix),
            StorageKind::Local => settings.path,
            StorageKind::Managed => String::new(),
            _ => format!("/{}", settings.prefix),
        };
        Self {
            id: target.id,
            name: target.name,
            kind: target.kind,
            location,
            endpoint: settings.endpoint,
            created_at: target.created_at,
            space,
            owner: None,
        }
    }
}

impl From<StorageTarget> for TargetView {
    fn from(target: StorageTarget) -> Self {
        Self::new(target, None)
    }
}

/// A server's backup settings for its form.
#[model]
pub struct BackupSettingsView {
    /// Empty when backups are off.
    pub target_id: String,
    pub keep_snapshots: u32,
    pub after_stop: bool,
}

impl From<Option<BackupPolicy>> for BackupSettingsView {
    fn from(policy: Option<BackupPolicy>) -> Self {
        match policy {
            Some(policy) => Self {
                target_id: policy.target_id.unwrap_or_default(),
                keep_snapshots: policy.keep_snapshots,
                after_stop: policy.after_stop,
            },
            None => Self { target_id: String::new(), keep_snapshots: DEFAULT_KEEP, after_stop: true },
        }
    }
}
