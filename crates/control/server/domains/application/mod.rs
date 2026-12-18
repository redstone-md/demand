//! Use cases of domains: connecting a zone, giving a server a name in it, and keeping the server's records
//! pointed at its public address.

mod assign;
mod reconcile;
#[cfg(test)]
mod tests;
mod zones;

use std::sync::{Arc, OnceLock};

use async_trait::async_trait;
use voltrs::{Error, Result};

pub use zones::ZoneUse;

use crate::auth::domain::{Role, User};
use crate::clouds::application::Sealer;
use crate::domains::domain::{DnsError, DnsProvider, DnsZone, ProviderFactory, ServerDomainRepository, ZoneRepository};
use crate::servers::domain::PublicAddress;

/// Where the domains module keeps its records.
pub struct Stores {
    pub zones: Arc<dyn ZoneRepository>,
    pub domains: Arc<dyn ServerDomainRepository>,
}

/// What the records of a server depend on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Target {
    pub owner_id: String,
    /// `None` without a machine; its host is `None` while the machine is offline.
    pub address: Option<PublicAddress>,
    /// SRV services of the server's game, such as `_minecraft._tcp`.
    pub services: Vec<String>,
}

/// Reads servers from the modules that own them; tests hand in a fixed list.
#[async_trait]
pub trait ServerDirectory: Send + Sync {
    /// `None` when the server no longer exists.
    async fn target(&self, server_id: &str) -> Result<Option<Target>>;
}

pub struct DomainService {
    zones: Arc<dyn ZoneRepository>,
    domains: Arc<dyn ServerDomainRepository>,
    sealer: Sealer,
    providers: Arc<dyn ProviderFactory>,
    /// Set at start, once the servers module exists.
    directory: OnceLock<Arc<dyn ServerDirectory>>,
    /// One change at a time, so an owner's save and the reconciler never write the same records twice.
    changing: tokio::sync::Mutex<()>,
}

impl DomainService {
    pub fn new(stores: Stores, sealer: Sealer, providers: Arc<dyn ProviderFactory>) -> Self {
        Self {
            zones: stores.zones,
            domains: stores.domains,
            sealer,
            providers,
            directory: OnceLock::new(),
            changing: tokio::sync::Mutex::new(()),
        }
    }

    pub fn attach(&self, directory: Arc<dyn ServerDirectory>) {
        let _ = self.directory.set(directory);
    }

    fn directory(&self) -> Result<&Arc<dyn ServerDirectory>> {
        self.directory.get().ok_or_else(|| Error::internal("domains started before servers"))
    }

    fn provider(&self, zone: &DnsZone) -> Result<Box<dyn DnsProvider>> {
        let token = self.sealer.open(&zone.sealed_token)?;
        Ok(self.providers.open(zone.provider, &token))
    }

    /// The zone if `viewer` owns it or is an admin; others get a 404.
    async fn visible_zone(&self, viewer: &User, id: &str) -> Result<DnsZone> {
        match self.zones.get(id).await? {
            Some(zone) if zone.owner_id == viewer.id || viewer.role == Role::Admin => Ok(zone),
            _ => Err(Error::not_found()),
        }
    }
}

/// A provider failure the owner can read and act on.
fn dns(error: DnsError) -> Error {
    Error::bad_request(error.to_string())
}
