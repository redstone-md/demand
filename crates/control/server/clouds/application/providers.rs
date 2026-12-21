//! The adapter of each connected account, kept for a while: a new one has to sign in to its cloud again.

use std::sync::Arc;
use std::time::Duration;

use demand_providers::ComputeProvider;
use demand_providers::aws::{Aws, AwsKeys};
use demand_providers::gcp::{Gcp, GcpKey};
use moka::sync::Cache;
use voltrs::Result;

use super::{CloudService, cloud};
use crate::clouds::domain::{CloudAccount, CloudProvider};

const IDLE: Duration = Duration::from_secs(30 * 60);
const MAX_ACCOUNTS: u64 = 1_000;

/// Emulators and fakes in place of the clouds' real endpoints, for tests.
#[derive(Default)]
pub struct Endpoints {
    pub ec2: Option<String>,
    pub gcp: Option<String>,
}

/// Adapters by account id. An account's key never changes, so an entry is only ever dropped.
pub(super) struct Connected(Cache<String, Arc<dyn ComputeProvider>>);

impl Default for Connected {
    fn default() -> Self {
        Self(Cache::builder().max_capacity(MAX_ACCOUNTS).time_to_idle(IDLE).build())
    }
}

impl Connected {
    pub fn drop_account(&self, id: &str) {
        self.0.invalidate(id);
    }
}

impl CloudService {
    pub(super) fn provider(&self, account: &CloudAccount) -> Result<Arc<dyn ComputeProvider>> {
        if let Some(provider) = self.connected.0.get(&account.id) {
            return Ok(provider);
        }
        let secret = self.sealer.open(&account.sealed_secret)?;
        let provider = self.connect(account.provider, &account.key_id, secret, &account.region)?;
        self.connected.0.insert(account.id.clone(), provider.clone());
        Ok(provider)
    }

    /// An adapter for a key, whether or not its account is stored yet.
    pub(super) fn connect(
        &self,
        provider: CloudProvider,
        key_id: &str,
        secret: String,
        region: &str,
    ) -> Result<Arc<dyn ComputeProvider>> {
        Ok(match provider {
            CloudProvider::Aws => {
                let keys =
                    AwsKeys { access_key_id: key_id.to_owned(), secret_access_key: secret, region: region.to_owned() };
                Arc::new(Aws::new(keys, self.endpoints.ec2.as_deref()))
            }
            CloudProvider::Gcp => {
                let key = GcpKey::parse(&secret).map_err(cloud)?;
                Arc::new(Gcp::new(key, region.to_owned(), self.endpoints.gcp.as_deref()).map_err(cloud)?)
            }
        })
    }
}
