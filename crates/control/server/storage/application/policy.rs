//! A server's backup settings: its storage, how many snapshots stay, and whether a stop backs it up.

use aes_gcm::Aes256Gcm;
use aes_gcm::aead::{KeyInit, OsRng};
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use voltrs::{Error, Result};

use super::{BackupServer, StorageService, invalid};
use crate::app::now;
use crate::storage::domain::{BackupPolicy, DEFAULT_KEEP};

pub const MAX_KEEP: u32 = 100;

/// The settings form. An empty target turns backups off.
pub struct PolicyDraft {
    pub target_id: String,
    pub keep_snapshots: String,
    pub after_stop: bool,
}

impl StorageService {
    /// The server's settings; a server never configured has no storage.
    pub async fn policy(&self, server_id: &str) -> Result<Option<BackupPolicy>> {
        self.policies.get(server_id).await
    }

    pub async fn save_policy(&self, server: &BackupServer, draft: PolicyDraft) -> Result<BackupPolicy> {
        let target_id = Some(draft.target_id.trim().to_owned()).filter(|id| !id.is_empty());
        if let Some(id) = &target_id {
            let owned = self.targets.get(id).await?.is_some_and(|target| target.owner_id == server.owner_id);
            if !owned {
                return Err(invalid("targetId", "Choose one of the owner's storage."));
            }
        }
        let keep = match draft.keep_snapshots.trim() {
            "" => DEFAULT_KEEP,
            text => text
                .parse::<u32>()
                .ok()
                .filter(|keep| (1..=MAX_KEEP).contains(keep))
                .ok_or_else(|| invalid("keepSnapshots", &format!("Keep 1 to {MAX_KEEP} snapshots.")))?,
        };
        let stored = self.policies.get(&server.id).await?;
        let moved = stored.as_ref().is_some_and(|stored| stored.target_id != target_id);
        let sealed_password = match stored {
            Some(stored) => stored.sealed_password,
            None => self.sealer.seal(&new_password())?,
        };
        let policy = BackupPolicy {
            server_id: server.id.clone(),
            target_id,
            keep_snapshots: keep,
            after_stop: draft.after_stop,
            sealed_password,
            updated_at: now(),
        };
        self.policies.save(&policy).await?;
        if moved {
            self.usage.forget(&server.id).await?;
            self.checks.forget(&server.id).await?;
            // The new storage holds no snapshot of it yet.
            self.changed(&server.id);
        }
        self.snapshots.forget(&server.id);
        Ok(policy)
    }

    /// Forgets a deleted server's usage, checks and snapshot list. Its settings stay: they hold the password of the
    /// repository left in the storage.
    pub async fn forget_server(&self, server_id: &str) -> Result<()> {
        self.snapshots.forget(server_id);
        self.checks.forget(server_id).await?;
        self.usage.forget(server_id).await
    }

    /// The repository password, for restoring with the restic or rustic CLI without Demand.
    pub async fn password(&self, server_id: &str) -> Result<String> {
        let policy = self.policies.get(server_id).await?.ok_or_else(|| Error::bad_request(NO_STORAGE))?;
        self.sealer.open(&policy.sealed_password)
    }
}

pub const NO_STORAGE: &str = "Choose a storage for this server's backups first.";

/// 256 random bits; repository passwords are never typed, only copied.
fn new_password() -> String {
    URL_SAFE_NO_PAD.encode(Aes256Gcm::generate_key(OsRng))
}
