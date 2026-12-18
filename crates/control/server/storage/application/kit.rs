//! The recovery kit: what a person needs, besides access to their storage, to restore backups without
//! Demand. It holds repository passwords and never any credential of the storage itself.

use serde::Serialize;
use voltrs::{Error, Result};

use super::{StorageService, join};
use crate::app::now;
use crate::storage::domain::{StorageKind, StorageTarget};

/// Raised when the format changes in a way readers must know about.
const KIT_VERSION: u32 = 1;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecoveryKit {
    pub format: &'static str,
    pub version: u32,
    /// Unix seconds.
    pub created_at: i64,
    pub target: KitTarget,
    pub servers: Vec<KitRepository>,
}

/// Where the repositories are; no keys or tokens.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KitTarget {
    pub name: String,
    pub kind: StorageKind,
    /// The OpenDAL service that reads the storage: s3, fs, gdrive, dropbox, onedrive or yandex-disk.
    pub service: &'static str,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub endpoint: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub region: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub bucket: String,
    /// The folder in the bucket or drive, or the absolute local folder, that holds the repositories.
    pub root: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KitRepository {
    pub server_id: String,
    pub server_name: String,
    /// The repository's folder, from the storage's root.
    pub repository: String,
    pub password: String,
}

/// A server to put in a kit.
pub struct KitServer {
    pub id: String,
    pub name: String,
}

impl StorageService {
    /// The kit of `target` for the given servers; servers that back up elsewhere are left out.
    pub async fn recovery_kit(&self, target: &StorageTarget, servers: &[KitServer]) -> Result<RecoveryKit> {
        let location = self.kit_target(target)?;
        let mut repositories = Vec::new();
        for server in servers {
            let Some(policy) = self.policies.get(&server.id).await? else { continue };
            if policy.target_id.as_deref() != Some(target.id.as_str()) {
                continue;
            }
            repositories.push(KitRepository {
                server_id: server.id.clone(),
                server_name: server.name.clone(),
                repository: join(&location.root, &server.id),
                password: self.sealer.open(&policy.sealed_password)?,
            });
        }
        Ok(RecoveryKit {
            format: "demand-recovery-kit",
            version: KIT_VERSION,
            created_at: now(),
            target: location,
            servers: repositories,
        })
    }

    /// The ids of the servers that back up to the target.
    pub async fn servers_using(&self, target_id: &str) -> Result<Vec<String>> {
        Ok(self.policies.using(target_id).await?.into_iter().map(|policy| policy.server_id).collect())
    }

    /// Refuses a Demand storage target while the bucket is not configured: a kit without it could not restore.
    fn kit_target(&self, target: &StorageTarget) -> Result<KitTarget> {
        let settings = target.settings.clone();
        let mut kit = KitTarget {
            name: target.name.clone(),
            kind: target.kind,
            service: target.kind.as_str(),
            endpoint: String::new(),
            region: String::new(),
            bucket: String::new(),
            root: settings.prefix.clone(),
        };
        match target.kind {
            StorageKind::S3 => {
                (kit.endpoint, kit.region, kit.bucket) = (settings.endpoint, settings.region, settings.bucket);
            }
            StorageKind::Local => (kit.service, kit.root) = ("fs", settings.path),
            StorageKind::Managed => {
                (kit.service, kit.root) = ("s3", target.owner_id.clone());
                let bucket = self.managed.as_ref().ok_or_else(|| Error::bad_request(super::managed::NOT_OFFERED))?;
                (kit.endpoint, kit.region) = (bucket.endpoint.clone(), bucket.region.clone());
                kit.bucket = bucket.bucket.clone();
            }
            _ => {}
        }
        Ok(kit)
    }
}
