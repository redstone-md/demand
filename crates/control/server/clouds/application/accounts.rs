//! Connecting and removing cloud accounts.

use voltrs::{Error, Result};

use super::{CloudService, checked_name, invalid};
use crate::app::now;
use crate::auth::domain::User;
use crate::clouds::domain::{CloudAccount, CloudProvider};

pub struct AccountDraft {
    pub provider: String,
    pub name: String,
    pub region: String,
    pub key_id: String,
    pub secret: String,
}

impl CloudService {
    /// Checks the keys with the cloud, then stores them sealed.
    pub async fn add_account(&self, owner: &User, draft: AccountDraft) -> Result<CloudAccount> {
        let provider = CloudProvider::parse(&draft.provider).ok_or_else(|| invalid("provider", "Choose a cloud."))?;
        let name = checked_name(&draft.name)?;
        let region = draft.region.trim().to_owned();
        if region.is_empty() || !region.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') {
            return Err(invalid("region", "Choose a region."));
        }
        let (key_id, secret) = (draft.key_id.trim().to_owned(), draft.secret.trim().to_owned());
        if key_id.is_empty() {
            return Err(invalid("keyId", "Paste the access key ID."));
        }
        if secret.is_empty() {
            return Err(invalid("secret", "Paste the secret access key."));
        }
        let account = CloudAccount {
            id: uuid::Uuid::now_v7().to_string(),
            owner_id: owner.id.clone(),
            provider,
            name,
            region,
            key_id,
            sealed_secret: self.sealer.seal(&secret)?,
            created_at: now(),
        };
        self.provider(&account)?.verify().await.map_err(|error| invalid("secret", &error.to_string()))?;
        self.accounts.insert(&account).await?;
        Ok(account)
    }

    pub async fn accounts(&self, owner: &User) -> Result<Vec<CloudAccount>> {
        self.accounts.list(&owner.id).await
    }

    pub async fn remove_account(&self, viewer: &User, id: &str) -> Result<CloudAccount> {
        let account = self.account(viewer, id).await?;
        if self.machines.count_in(&account.id).await? > 0 {
            return Err(Error::bad_request("Delete the machines of this account first."));
        }
        // The account first: if it stays, its credits stay with it.
        self.accounts.delete(&account.id).await?;
        self.budgets.delete(&account.id).await?;
        Ok(account)
    }
}
