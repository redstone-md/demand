//! Storage settings from the environment: OAuth apps of cloud drives, and the operator's managed bucket.

use voltrs::{Error, Result, log};

use crate::config::{credentials, var};
use crate::storage::domain::StorageKind;
use crate::storage::oauth::DriveApp;

/// Free space each account gets in Demand storage when `DEMAND_STORAGE_QUOTA_GB` is not set.
const DEFAULT_QUOTA_GB: u64 = 5;
const GB: u64 = 1024 * 1024 * 1024;

#[derive(Clone, Default)]
pub struct StorageConfig {
    /// Drives whose `<PREFIX>_CLIENT_ID` and `<PREFIX>_CLIENT_SECRET` are set, and those with a client built
    /// into Demand.
    pub drives: Vec<DriveApp>,
    /// `None` on self-hosted instances without a managed bucket: no "Demand storage" target then.
    pub managed: Option<ManagedBucket>,
}

/// The operator's S3 bucket; each account's repositories live under `<bucket>/<account id>/`.
#[derive(Clone, Debug)]
pub struct ManagedBucket {
    pub endpoint: String,
    pub region: String,
    pub bucket: String,
    pub access_key_id: String,
    pub secret_access_key: String,
    /// The role control assumes for each account's short-lived keys; the operator's keys never leave control.
    pub role_arn: String,
    pub quota_bytes: u64,
}

impl StorageConfig {
    pub fn from_env() -> Result<Self> {
        let drives = StorageKind::DRIVES
            .into_iter()
            .filter_map(|kind| DriveApp::choose(kind, credentials(env_prefix(kind))))
            .collect();
        Ok(Self { drives, managed: ManagedBucket::from_env()? })
    }
}

impl ManagedBucket {
    fn from_env() -> Result<Option<Self>> {
        let (Some(bucket), Some(access_key_id), Some(secret_access_key)) = (
            var("DEMAND_STORAGE_BUCKET"),
            var("DEMAND_STORAGE_ACCESS_KEY_ID"),
            var("DEMAND_STORAGE_SECRET_ACCESS_KEY"),
        ) else {
            return Ok(None);
        };
        // Without a role every agent would need the bucket's own keys, which reach every account's folder.
        let Some(role_arn) = var("DEMAND_STORAGE_ROLE_ARN") else {
            log::warn("Demand storage is off: set DEMAND_STORAGE_ROLE_ARN so agents get keys for one account only");
            return Ok(None);
        };
        let quota_gb = match var("DEMAND_STORAGE_QUOTA_GB") {
            Some(text) => text
                .trim()
                .parse::<u64>()
                .map_err(|_| Error::internal("DEMAND_STORAGE_QUOTA_GB must be a whole number of gigabytes"))?,
            None => DEFAULT_QUOTA_GB,
        };
        Ok(Some(Self {
            endpoint: var("DEMAND_STORAGE_ENDPOINT").unwrap_or_default(),
            region: var("DEMAND_STORAGE_REGION").unwrap_or_default(),
            bucket,
            access_key_id,
            secret_access_key,
            role_arn,
            quota_bytes: quota_gb.saturating_mul(GB),
        }))
    }
}

/// The environment prefix of a drive's OAuth app: `GDRIVE_CLIENT_ID`, `YANDEX_DISK_CLIENT_SECRET`. Other
/// kinds have none.
pub fn env_prefix(kind: StorageKind) -> &'static str {
    match kind {
        StorageKind::Gdrive => "GDRIVE",
        StorageKind::Dropbox => "DROPBOX",
        StorageKind::Onedrive => "ONEDRIVE",
        StorageKind::YandexDisk => "YANDEX_DISK",
        StorageKind::S3 | StorageKind::Local | StorageKind::Managed => "",
    }
}
