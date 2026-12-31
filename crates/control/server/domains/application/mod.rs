//! Use cases of domains: connecting a zone, giving a server a name in it, and keeping the server's records
//! pointed at its public address.

mod apply;
mod assign;
mod by_country;
mod cleanup;
mod locks;
mod reconcile;
#[cfg(test)]
mod tests;
mod zones;

use std::collections::HashSet;
use std::sync::{Arc, Mutex, OnceLock};

use async_trait::async_trait;
use voltrs::{Error, Result};

pub use assign::{NameDraft, Which};
pub use by_country::{NameServers, Way};
pub use reconcile::{host_ip, reachable};
pub use zones::ZoneUse;

use crate::access::domain::{Actor, Capability};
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
    /// The server's bridges, for a name that leads by country; empty for every other name.
    pub ways: Vec<Way>,
}

/// Reads servers from the modules that own them; tests hand in a fixed list.
#[async_trait]
pub trait ServerDirectory: Send + Sync {
    /// For the server's own address, or that of its further bridge `leads_to`; the server's own again once that
    /// bridge is gone. For `BY_COUNTRY` also with all its bridges, while it has more than one. `None` when the server no longer exists.
    async fn target(&self, server_id: &str, leads_to: Option<&str>) -> Result<Option<Target>>;
}

pub struct DomainService {
    zones: Arc<dyn ZoneRepository>,
    domains: Arc<dyn ServerDomainRepository>,
    sealer: Sealer,
    providers: Arc<dyn ProviderFactory>,
    /// Set at start, once the servers module exists.
    directory: OnceLock<Arc<dyn ServerDirectory>>,
    /// Set with it.
    name_servers: OnceLock<Arc<dyn NameServers>>,
    /// The names by country the bridges were last told, each with where it leads.
    published: Mutex<HashSet<(String, Option<String>)>>,
    /// Asks for a pass now instead of at the next beat.
    pub hurry: tokio::sync::Notify,
    locks: locks::Locks,
}

impl DomainService {
    pub fn new(stores: Stores, sealer: Sealer, providers: Arc<dyn ProviderFactory>) -> Self {
        Self {
            zones: stores.zones,
            domains: stores.domains,
            sealer,
            providers,
            directory: OnceLock::new(),
            name_servers: OnceLock::new(),
            published: Mutex::default(),
            hurry: tokio::sync::Notify::new(),
            locks: locks::Locks::default(),
        }
    }

    pub fn attach(&self, directory: Arc<dyn ServerDirectory>, name_servers: Arc<dyn NameServers>) {
        let _ = self.directory.set(directory);
        let _ = self.name_servers.set(name_servers);
    }

    fn directory(&self) -> Result<&Arc<dyn ServerDirectory>> {
        self.directory.get().ok_or_else(|| Error::internal("domains started before servers"))
    }

    fn provider(&self, zone: &DnsZone) -> Result<Box<dyn DnsProvider>> {
        let token = self.sealer.open(&zone.sealed_token)?;
        Ok(self.providers.open(zone.provider, &token))
    }

    /// The zone if `actor` may manage its owner's domains: 404 when they cannot see it, 403 when they only
    /// lack the permission.
    async fn visible_zone(&self, actor: &Actor, id: &str) -> Result<DnsZone> {
        let zone = self.zones.get(id).await?.ok_or_else(Error::not_found)?;
        actor.require(&zone.owner_id, Capability::DomainsManage, None)?;
        Ok(zone)
    }
}

/// A provider failure the owner can read and act on.
fn dns(error: DnsError) -> Error {
    Error::bad_request(error.to_string())
}
