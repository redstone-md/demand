//! Domains: DNS zones an owner connects, and the records Demand keeps in them for servers.

mod name;
mod provider;
mod records;
mod services;
#[cfg(test)]
mod tests;

use async_trait::async_trait;
use voltrs::prelude::*;

pub use name::{check_name, check_record_names, check_zone, fqdn, publishable};
pub use provider::{DnsError, DnsProvider, ProviderFactory, ZoneInfo};
pub use records::{
    DesiredRecord, ExistingRecord, Ownership, RecordData, TTL, delegated, desired, marker, name_server, names,
    ownership, plan,
};
pub use services::srv_services;

/// The DNS services Demand can manage records in. Hetzner DNS, deSEC and Route 53 are planned.
#[model]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum DnsProviderKind {
    Cloudflare,
}

impl DnsProviderKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Cloudflare => "cloudflare",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "cloudflare" => Some(Self::Cloudflare),
            _ => None,
        }
    }
}

/// A zone an owner connected, with the provider token that edits it.
#[derive(Clone, Debug)]
pub struct DnsZone {
    pub id: String,
    pub owner_id: String,
    pub provider: DnsProviderKind,
    /// The zone's domain, such as `example.com`.
    pub name: String,
    /// The provider's id of the zone.
    pub zone_id: String,
    /// Sealed with the master key.
    pub sealed_token: String,
    /// Unix seconds.
    pub created_at: i64,
}

/// Whether a server's records match what it should have.
#[model]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum DomainStatus {
    /// Not applied yet, such as while the machine is offline and its address unknown.
    Pending,
    Applied,
    Error,
}

impl DomainStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Applied => "applied",
            Self::Error => "error",
        }
    }

    pub fn parse(value: &str) -> Self {
        match value {
            "applied" => Self::Applied,
            "error" => Self::Error,
            _ => Self::Pending,
        }
    }
}

/// A name the server had before a rename, whose records stay until the new name is applied and they are
/// deleted; kept on the row so a failed cleanup is retried.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct RetiredName {
    pub zone_id: String,
    pub name: String,
    pub record_ids: Vec<String>,
    /// Where it led, for when it becomes the server's name again.
    #[serde(default)]
    pub leads_to: Option<String>,
}

/// Where a name leads that sends each player to the bridge of their country, instead of the id of one bridge.
pub const BY_COUNTRY: &str = "country";

/// The most names a server can have.
pub const MAX_NAMES: usize = 10;

/// A name of a server in one of its owner's zones, and the records Demand made for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServerDomain {
    /// Marks its records at the provider. A server's first name carries the server's id.
    pub id: String,
    pub server_id: String,
    /// The further bridge whose address the name has, or `BY_COUNTRY`; `None` for the server's own address.
    pub leads_to: Option<String>,
    /// The `DnsZone` id, not the provider's.
    pub zone_id: String,
    /// The labels before the zone, such as `smp` for `smp.example.com`.
    pub name: String,
    /// Provider ids of the records Demand created.
    pub record_ids: Vec<String>,
    /// The `ip:port` the records point at since their last successful change.
    pub applied_address: Option<String>,
    pub status: DomainStatus,
    /// Why the last change failed, or why it waits.
    pub message: Option<String>,
    /// Earlier names whose records are still to be deleted.
    pub retired: Vec<RetiredName>,
    /// Unix seconds.
    pub updated_at: i64,
}

impl ServerDomain {
    /// A row with no current name, kept only so the records of `retired` names are deleted on a later pass,
    /// such as after a refused first name whose records could not be deleted at once. Its zone is empty, so
    /// it never shows as the server's name and is never applied; its name is its id, which keeps
    /// it apart from every other row in the unique index on zone and name.
    pub fn cleanup(id: &str, server_id: &str, retired: Vec<RetiredName>, updated_at: i64) -> Self {
        Self {
            id: id.to_owned(),
            server_id: server_id.to_owned(),
            leads_to: None,
            zone_id: String::new(),
            name: id.to_owned(),
            record_ids: Vec::new(),
            applied_address: None,
            status: DomainStatus::Pending,
            message: None,
            retired,
            updated_at,
        }
    }

    /// Whether the row only holds records still to be deleted.
    pub fn is_cleanup(&self) -> bool {
        self.zone_id.is_empty()
    }

    /// The server's current name, as it is retired by a rename.
    pub fn retire(&self) -> RetiredName {
        RetiredName {
            zone_id: self.zone_id.clone(),
            name: self.name.clone(),
            record_ids: self.record_ids.clone(),
            leads_to: self.leads_to.clone(),
        }
    }
}

#[async_trait]
pub trait ZoneRepository: Send + Sync {
    async fn insert(&self, zone: &DnsZone) -> Result<()>;
    async fn get(&self, id: &str) -> Result<Option<DnsZone>>;
    /// The owner's zones, by name.
    async fn list(&self, owner_id: &str) -> Result<Vec<DnsZone>>;
    async fn delete(&self, id: &str) -> Result<()>;
    /// Replaces the sealed token of zone `id`.
    async fn set_token(&self, id: &str, sealed_token: &str) -> Result<()>;
}

#[async_trait]
pub trait ServerDomainRepository: Send + Sync {
    async fn get(&self, id: &str) -> Result<Option<ServerDomain>>;
    /// The server's names, oldest first, with rows that only hold records to delete.
    async fn of_server(&self, server_id: &str) -> Result<Vec<ServerDomain>>;
    /// Inserts or replaces the row.
    async fn save(&self, domain: &ServerDomain) -> Result<()>;
    async fn delete(&self, id: &str) -> Result<()>;
    /// Every row, for the reconciler.
    async fn all(&self) -> Result<Vec<ServerDomain>>;
    /// The rows in zone `zone_id`.
    async fn using(&self, zone_id: &str) -> Result<Vec<ServerDomain>>;
    /// The row that has `name` in zone `zone_id`, if any.
    async fn by_name(&self, zone_id: &str, name: &str) -> Result<Option<ServerDomain>>;
}
