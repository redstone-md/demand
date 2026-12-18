//! Adding, listing, checking and removing storage targets.

use std::time::Duration;

use demand_protocol::v1::{BackupRequest, CheckStorage, backup_request, backup_update};
use voltrs::{Error, Result};

use super::{StorageService, invalid};
use crate::access::domain::Actor;
use crate::app::now;
use crate::auth::domain::User;
use crate::storage::domain::{StorageKind, StorageTarget, TargetSettings};

const MAX_NAME: usize = 60;
const MAX_FIELD: usize = 512;
/// Writing and deleting one small file; slow links and cold buckets get some slack.
const CHECK_TIMEOUT: Duration = Duration::from_secs(60);

/// The add form; each kind reads its own fields.
#[derive(Default)]
pub struct TargetDraft {
    pub kind: String,
    pub name: String,
    pub endpoint: String,
    pub region: String,
    pub bucket: String,
    pub prefix: String,
    pub access_key_id: String,
    pub secret: String,
    pub path: String,
}

impl StorageService {
    pub async fn add_target(&self, owner: &User, draft: TargetDraft) -> Result<StorageTarget> {
        let kind = StorageKind::parse(&draft.kind).ok_or_else(|| invalid("kind", "Choose a kind of storage."))?;
        let name = draft.name.trim();
        if name.is_empty() || name.chars().count() > MAX_NAME {
            return Err(invalid("name", &format!("Use 1 to {MAX_NAME} characters.")));
        }
        let field = |value: &str| value.trim().chars().take(MAX_FIELD).collect::<String>();
        let (settings, secret) = match kind {
            StorageKind::S3 => {
                let settings = TargetSettings {
                    endpoint: field(&draft.endpoint),
                    region: field(&draft.region),
                    bucket: field(&draft.bucket),
                    prefix: field(&draft.prefix).trim_matches('/').to_owned(),
                    access_key_id: field(&draft.access_key_id),
                    path: String::new(),
                };
                if !settings.endpoint.is_empty() && !settings.endpoint.starts_with("http") {
                    return Err(invalid("endpoint", "Use a URL such as https://s3.example.com."));
                }
                if settings.bucket.is_empty() {
                    return Err(invalid("bucket", "Name the bucket."));
                }
                if settings.access_key_id.is_empty() {
                    return Err(invalid("accessKeyId", "Paste the access key ID."));
                }
                let secret = draft.secret.trim();
                if secret.is_empty() {
                    return Err(invalid("secret", "Paste the secret access key."));
                }
                (settings, Some(self.sealer.seal(secret)?))
            }
            StorageKind::Local => {
                let path = field(&draft.path);
                if !path.starts_with('/') || path.split('/').any(|part| part == "..") {
                    return Err(invalid("path", "Use an absolute path such as /mnt/backups."));
                }
                (TargetSettings { path: path.trim_end_matches('/').to_owned(), ..TargetSettings::default() }, None)
            }
            _ => return Err(invalid("kind", "Connect a cloud drive with its Connect button.")),
        };
        let target = StorageTarget {
            id: uuid::Uuid::now_v7().to_string(),
            owner_id: owner.id.clone(),
            name: name.to_owned(),
            kind,
            settings,
            sealed_secret: secret,
            created_at: now(),
        };
        self.targets.insert(&target).await?;
        Ok(target)
    }

    /// The owner's targets, Demand storage first when this instance offers it.
    pub async fn targets(&self, owner_id: &str) -> Result<Vec<StorageTarget>> {
        self.ensure_managed(owner_id).await?;
        let mut targets = self.targets.list(owner_id).await?;
        targets.retain(|target| target.kind != StorageKind::Managed || self.offers_managed());
        targets.sort_by_key(|target| target.kind != StorageKind::Managed);
        Ok(targets)
    }

    pub async fn remove_target(&self, actor: &Actor, id: &str) -> Result<StorageTarget> {
        let target = self.target(actor, id).await?;
        if target.kind == StorageKind::Managed {
            return Err(Error::bad_request("Demand storage comes with the account and cannot be deleted."));
        }
        if self.policies.count_using(&target.id).await? > 0 {
            return Err(Error::bad_request("Servers back up to this storage. Choose another one for them first."));
        }
        self.targets.delete(&target.id).await?;
        Ok(target)
    }

    /// Writes, reads back and deletes a small file in the target from one of the owner's connected machines,
    /// the way snapshots will reach it. Returns that machine's name.
    pub async fn check_target(&self, actor: &Actor, id: &str) -> Result<String> {
        let target = self.target(actor, id).await?;
        let fleet = self.fleet()?;
        let machine = fleet
            .owned_by(&target.owner_id)
            .await?
            .into_iter()
            .find(|state| state.live.is_some())
            .ok_or_else(|| Error::bad_request("Start one of your machines: the check runs from it."))?
            .machine;
        let request = BackupRequest {
            request_id: 0,
            server_id: String::new(),
            repository: Some(self.repository(&target, "", String::new()).await?),
            op: Some(backup_request::Op::Check(CheckStorage {})),
        };
        let mut stream = fleet.backup(&machine.id, request).await?;
        let answer = tokio::time::timeout(CHECK_TIMEOUT, async {
            while let Some(body) = stream.recv().await {
                match body {
                    backup_update::Body::Progress(_) => continue,
                    backup_update::Body::Error(error) => return Err(Error::bad_request(error)),
                    _ => return Ok(()),
                }
            }
            Err(Error::bad_request("The machine disconnected during the check."))
        });
        answer.await.map_err(|_| Error::bad_request("The check took too long; try again."))??;
        Ok(machine.name)
    }
}
