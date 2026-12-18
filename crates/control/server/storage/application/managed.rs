//! "Demand storage": the operator's bucket, offered to every account with a quota. Each account has one
//! stored target of kind `managed`, created when its storage is first listed; its repositories live under
//! `<bucket>/<account id>/<server id>`.

use demand_protocol::v1::S3Location;
use voltrs::{Error, Result};

use super::StorageService;
use crate::app::now;
use crate::storage::domain::{StorageKind, StorageTarget, TargetSettings};

pub(super) const NOT_OFFERED: &str = "Demand storage is not offered on this instance any more. Choose another storage.";

impl StorageService {
    /// Whether this instance offers Demand storage.
    pub fn offers_managed(&self) -> bool {
        self.managed.is_some()
    }

    /// The account's Demand storage target, created on first use.
    pub(super) async fn ensure_managed(&self, owner_id: &str) -> Result<()> {
        if self.managed.is_none() {
            return Ok(());
        }
        let id = format!("managed-{owner_id}");
        if self.targets.get(&id).await?.is_some() {
            return Ok(());
        }
        let target = StorageTarget {
            id: id.clone(),
            owner_id: owner_id.to_owned(),
            name: StorageKind::Managed.title().to_owned(),
            kind: StorageKind::Managed,
            settings: TargetSettings::default(),
            sealed_secret: None,
            created_at: now(),
        };
        // Two pages loading at once may both try; the second insert fails on the key and the row exists.
        if let Err(error) = self.targets.insert(&target).await
            && self.targets.get(&id).await?.is_none()
        {
            return Err(error);
        }
        Ok(())
    }

    /// The bucket and folder of a server's repository, with keys STS issued for the account's folder only:
    /// account owners control their agents, so the operator's keys must never reach one.
    pub(super) async fn managed_location(&self, target: &StorageTarget, server_id: &str) -> Result<S3Location> {
        let (bucket, issuer) =
            self.managed.as_ref().zip(self.issuer.as_ref()).ok_or_else(|| Error::bad_request(NOT_OFFERED))?;
        let keys = issuer.scoped(&target.owner_id).await?;
        Ok(S3Location {
            endpoint: bucket.endpoint.clone(),
            region: bucket.region.clone(),
            bucket: bucket.bucket.clone(),
            root: super::join(&target.owner_id, server_id),
            access_key_id: keys.access_key_id,
            secret_access_key: keys.secret_access_key,
            session_token: keys.session_token,
        })
    }

    /// The account's quota in Demand storage, in bytes.
    pub(super) fn managed_quota(&self) -> Option<u64> {
        self.managed.as_ref().map(|bucket| bucket.quota_bytes)
    }
}
