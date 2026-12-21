//! Connecting and removing cloud accounts.

use demand_providers::gcp::GcpKey;
use voltrs::{Error, Result, log};

use super::{CloudService, checked_name, invalid};
use crate::access::domain::Actor;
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
        if !provider.catalog().regions.contains(&region.as_str()) {
            return Err(invalid("region", "Choose a region."));
        }
        let (key_id, secret) = key(provider, draft.key_id.trim(), draft.secret.trim())?;
        let refused = |message: &str| invalid("secret", message);
        let cloud = self.connect(provider, &key_id, secret.clone(), &region);
        cloud.map_err(|error| refused(error.message()))?.verify().await.map_err(|error| refused(&error.to_string()))?;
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
        self.accounts.insert(&account).await?;
        Ok(account)
    }

    /// The cloud accounts the actor may manage: theirs, then those of owners who granted it.
    pub async fn accounts(&self, actor: &Actor) -> Result<Vec<CloudAccount>> {
        let mut accounts = Vec::new();
        for owner_id in super::managed_owners(actor) {
            accounts.extend(self.accounts.list(&owner_id).await?);
        }
        Ok(accounts)
    }

    pub async fn remove_account(&self, actor: &Actor, id: &str) -> Result<CloudAccount> {
        let account = self.account(actor, id).await?;
        if self.machines.count_in(&account.id).await? > 0 {
            return Err(Error::bad_request("Delete the machines of this account first."));
        }
        // Best effort: a key revoked first must not keep the account here for ever.
        let forgotten = match self.provider(&account) {
            Ok(provider) => provider.forget().await.map_err(|error| error.to_string()),
            Err(error) => Err(error.message().to_owned()),
        };
        if let Err(error) = forgotten {
            log::warn(&format!("cloud account {}: its firewall rule may be left: {error}", account.id));
        }
        self.connected.drop_account(&account.id);
        // The account first: if it stays, its credits stay with it.
        self.accounts.delete(&account.id).await?;
        self.budgets.delete(&account.id).await?;
        Ok(account)
    }
}

/// The public and the secret half of a pasted key. Google's file holds both, so its form has one field.
fn key(provider: CloudProvider, key_id: &str, secret: &str) -> Result<(String, String)> {
    match provider {
        CloudProvider::Aws if key_id.is_empty() => Err(invalid("keyId", "Paste the access key ID.")),
        CloudProvider::Aws if secret.is_empty() => Err(invalid("secret", "Paste the secret access key.")),
        CloudProvider::Aws => Ok((key_id.to_owned(), secret.to_owned())),
        CloudProvider::Gcp => {
            let key = GcpKey::parse(secret).map_err(|error| invalid("secret", &error.to_string()))?;
            Ok((key.client_email, secret.to_owned()))
        }
    }
}
