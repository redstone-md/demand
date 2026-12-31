//! What domain pages receive: never a token.

use voltrs::prelude::*;

use crate::domains::application::{Target, ZoneUse, host_ip, reachable};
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
    pub id: String,
    /// The further bridge it leads to, or `country`; `None` for the server's own address, also once that bridge is gone.
    pub leads_to: Option<String>,
    pub zone_id: String,
    pub name: String,
    /// `name.zone`.
    pub host: String,
    pub status: DomainStatus,
    /// Why it waits or failed.
    pub message: Option<String>,
    /// The `ip:port` the records point at.
    pub applied_address: Option<String>,
    /// What players type once the records point at the address it leads to now: the name alone with SRV, else
    /// `name:port`; `None` while they point elsewhere.
    pub connect: Option<String>,
}

impl ServerDomainView {
    pub fn new(domain: ServerDomain, zone: &DnsZone, target: &Target) -> Self {
        let host = format!("{}.{}", domain.name, zone.name);
        let live = target.points_at();
        let current = domain.status == DomainStatus::Applied && live.is_some() && domain.applied_address == live;
        let connect =
            target.address.as_ref().filter(|_| current).map(|address| {
                if target.services.is_empty() { format!("{host}:{}", address.port) } else { host.clone() }
            });
        Self {
            id: domain.id,
            leads_to: domain.leads_to,
            host,
            connect,
            zone_id: domain.zone_id,
            name: domain.name,
            status: domain.status,
            message: domain.message,
            applied_address: domain.applied_address,
        }
    }
}

/// An address of the server a name can lead to.
#[model]
pub struct DomainWay {
    /// The further bridge, or `country` for the player's own; `None` for the server's own address.
    pub id: Option<String>,
    /// The bridge's machine; `None` for the server's own address.
    pub machine: Option<String>,
    /// Its public IP, for the record preview; `None` while it is offline or its host name has none.
    pub ip: Option<String>,
    /// Whether records can point at `ip`; a private or reserved address cannot.
    pub publishable: bool,
    pub port: u16,
    /// Codes of the countries a name that leads by country sends here.
    pub countries: Vec<String>,
}

impl DomainWay {
    /// `port` is the server's own, for one without a machine.
    pub fn new(id: Option<String>, machine: Option<String>, target: &Target, port: u16) -> Self {
        let host = target.address.as_ref().and_then(|address| address.host.as_deref());
        Self {
            id,
            machine,
            publishable: host.is_some_and(reachable),
            ip: host.filter(|host| host_ip(host).is_some()).map(str::to_owned),
            // A bridge listens on its own port.
            port: target.address.as_ref().map_or(port, |address| address.port),
            countries: Vec::new(),
        }
    }
}

/// The Domain section of a server's settings, and its connect address.
#[model]
pub struct DomainPanel {
    /// The server owner's zones; empty until one is connected.
    pub zones: Vec<ZoneChoice>,
    /// The server's names, oldest first.
    pub names: Vec<ServerDomainView>,
    /// The server's own address, then those of its further bridges.
    pub ways: Vec<DomainWay>,
    /// SRV services the game uses, such as `_minecraft._tcp`.
    pub services: Vec<String>,
    pub max_names: usize,
}

impl DomainPanel {
    /// What players type for the first name that works now.
    pub fn connect(&self) -> Option<String> {
        self.names.iter().find_map(|name| name.connect.clone())
    }
}
