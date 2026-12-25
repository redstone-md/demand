//! What domain pages receive: never a token.

use voltrs::prelude::*;

use crate::domains::application::{Target, ZoneUse, endpoint, host_ip, reachable};
use crate::domains::domain::{DnsProviderKind, DnsZone, DomainStatus, ServerDomain, ZoneInfo};

/// A connected zone on the Domains page.
#[model]
pub struct ZoneView {
    pub id: String,
    pub name: String,
    pub provider: DnsProviderKind,
    /// How many servers have a name in it.
    pub servers: u32,
    /// Unix seconds.
    pub created_at: i64,
    /// The owner's name when the zone is shared with the viewer; `None` on their own.
    pub owner: Option<String>,
}

impl ZoneView {
    pub fn owned_by(self, owner: Option<String>) -> Self {
        Self { owner, ..self }
    }
}

impl From<ZoneUse> for ZoneView {
    fn from(item: ZoneUse) -> Self {
        let zone = item.zone;
        Self {
            id: zone.id,
            name: zone.name,
            provider: zone.provider,
            servers: u32::try_from(item.servers).unwrap_or(u32::MAX),
            created_at: zone.created_at,
            owner: None,
        }
    }
}

/// A zone to pick: one a token can edit, or one the owner connected.
#[model]
pub struct ZoneChoice {
    pub id: String,
    pub name: String,
}

impl From<ZoneInfo> for ZoneChoice {
    fn from(zone: ZoneInfo) -> Self {
        Self { id: zone.id, name: zone.name }
    }
}

impl From<&DnsZone> for ZoneChoice {
    fn from(zone: &DnsZone) -> Self {
        Self { id: zone.id.clone(), name: zone.name.clone() }
    }
}

/// A server's name and the state of its records.
#[model]
pub struct ServerDomainView {
    pub zone_id: String,
    pub name: String,
    /// `name.zone`.
    pub host: String,
    pub status: DomainStatus,
    /// Why it waits or failed.
    pub message: Option<String>,
    /// The `ip:port` the records point at.
    pub applied_address: Option<String>,
}

impl ServerDomainView {
    pub fn new(domain: ServerDomain, zone: &DnsZone) -> Self {
        Self {
            host: format!("{}.{}", domain.name, zone.name),
            zone_id: domain.zone_id,
            name: domain.name,
            status: domain.status,
            message: domain.message,
            applied_address: domain.applied_address,
        }
    }
}

/// The Domain field of a server's settings, and its connect address.
#[model]
pub struct DomainPanel {
    /// The server owner's zones; empty until one is connected.
    pub zones: Vec<ZoneChoice>,
    pub current: Option<ServerDomainView>,
    /// The server's public IP, for the record preview; `None` while its machine is offline or its host name has none.
    pub ip: Option<String>,
    /// Whether records can point at `ip`; a private or reserved address cannot.
    pub publishable: bool,
    pub port: u16,
    /// SRV services the game uses, such as `_minecraft._tcp`.
    pub services: Vec<String>,
    /// What players type once the records point at the server's current address: the name alone with SRV,
    /// else `name:port`; `None` while they point elsewhere.
    pub connect: Option<String>,
}

impl DomainPanel {
    pub fn new(zones: &[DnsZone], current: Option<ServerDomainView>, target: Target, port: u16) -> Self {
        // A bridge listens on its own port.
        let port = target.address.as_ref().map_or(port, |address| address.port);
        let live = target.address.as_ref().and_then(endpoint);
        let current_records = |domain: &&ServerDomainView| {
            domain.status == DomainStatus::Applied && live.is_some() && domain.applied_address == live
        };
        let connect = current.as_ref().filter(current_records).map(|domain| {
            if target.services.is_empty() { format!("{}:{port}", domain.host) } else { domain.host.clone() }
        });
        Self {
            zones: zones.iter().map(ZoneChoice::from).collect(),
            current,
            publishable: target.address.as_ref().and_then(|address| address.host.as_deref()).is_some_and(reachable),
            ip: target.address.and_then(|address| address.host).filter(|host| host_ip(host).is_some()),
            port,
            services: target.services,
            connect,
        }
    }
}
