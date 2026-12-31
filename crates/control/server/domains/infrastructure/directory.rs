//! The servers the reconciler keeps records for, read from the servers, games and machines modules.

use std::net::IpAddr;
use std::time::Duration;

use async_trait::async_trait;
use demand_protocol::v1::Feature;
use futures_util::future::join_all;
use moka::sync::Cache;
use voltrs::{AppHandle, Result};

use crate::bridges::Bridges;
use crate::bridges::domain::Bridge;
use crate::domains::application::{ServerDirectory, Target, Way, host_ip};
use crate::domains::domain::{BY_COUNTRY, publishable, srv_services};
use crate::games::Games;
use crate::machines::Machines;
use crate::servers::Servers;

/// Pages wait for this too.
const LOOKUP: Duration = Duration::from_secs(2);
/// Servers at one entrance share an answer, also that there is none; shorter than the time between two passes.
const KEPT: Duration = Duration::from_secs(10);
const NAMES: u64 = 1_000;

pub struct AppDirectory {
    app: AppHandle,
    /// IPs of host names.
    names: Cache<String, Option<IpAddr>>,
}

impl AppDirectory {
    pub fn new(app: AppHandle) -> Self {
        Self { app, names: Cache::builder().max_capacity(NAMES).time_to_live(KEPT).build() }
    }

    async fn way(&self, bridge: Bridge, host: Option<String>) -> Result<Way> {
        let machines = &self.app.state::<Machines>().service;
        // Also one with a host of its own cannot answer while its agent is away.
        let host = host.filter(|_| machines.live().status(&bridge.machine_id).is_some());
        let ip = match host {
            Some(host) => match host_ip(&host) {
                Some(ip) => Some(ip),
                None => self.ip_of(&host).await,
            },
            None => None,
        };
        Ok(Way {
            machine: machines.get(&bridge.machine_id).await?.map(|machine| machine.name).unwrap_or_default(),
            outdated: machines.lacks(&bridge.machine_id, Feature::NameServer),
            machine_id: bridge.machine_id,
            ip,
            port: bridge.port,
            countries: bridge.countries,
        })
    }

    async fn ip_of(&self, name: &str) -> Option<IpAddr> {
        if let Some(known) = self.names.get(name) {
            return known;
        }
        let ip = lookup(name).await;
        self.names.insert(name.to_owned(), ip);
        ip
    }
}

#[async_trait]
impl ServerDirectory for AppDirectory {
    async fn target(&self, server_id: &str, leads_to: Option<&str>) -> Result<Option<Target>> {
        let servers = &self.app.state::<Servers>().service;
        let Some(server) = servers.find(server_id).await? else { return Ok(None) };
        let egg = self.app.state::<Games>().catalog.egg(&server.egg_id).await?;
        let services = egg.as_ref().map(srv_services).unwrap_or_default();
        let beside = match leads_to {
            Some(id) if id != BY_COUNTRY => self.app.state::<Bridges>().service.extra_address(server_id, id).await?,
            _ => None,
        };
        let mut address = match beside {
            Some(address) => Some(address),
            None => servers.public_address(&server, &self.app.state::<Machines>().service).await?,
        };
        let bridges = &self.app.state::<Bridges>().service;
        let mut ways = match leads_to {
            Some(BY_COUNTRY) => bridges.ways(server_id).await?,
            _ => Vec::new(),
        };
        if ways.len() < 2 {
            ways.clear();
        }
        let ways = join_all(ways.into_iter().map(|(bridge, host)| self.way(bridge, host))).await;
        // An entrance beside the panel, or one the owner named, is known by its name.
        if let Some(address) = &mut address
            && let Some(name) = address.host.as_deref().filter(|host| host_ip(host).is_none())
            && let Some(ip) = self.ip_of(name).await
        {
            address.host = Some(ip.to_string());
        }
        Ok(Some(Target {
            owner_id: server.owner_id,
            address,
            services,
            ways: ways.into_iter().collect::<Result<_>>()?,
        }))
    }
}

async fn lookup(name: &str) -> Option<IpAddr> {
    let found = tokio::time::timeout(LOOKUP, tokio::net::lookup_host((name, 0))).await.ok()?.ok()?;
    choose(found.map(|address| address.ip()))
}

/// The same one of several every time, or the records would change with each look: public ones first, then IPv4.
fn choose(found: impl Iterator<Item = IpAddr>) -> Option<IpAddr> {
    found.min_by_key(|ip| (!publishable(*ip), ip.is_ipv6(), *ip))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_with_several_addresses_always_gives_the_same_public_one() {
        let ips = ["10.0.0.1", "2606:4700::1", "8.8.8.8", "8.8.4.4"].map(|ip| ip.parse::<IpAddr>().unwrap());
        assert_eq!(choose(ips.into_iter()), Some(ips[3]));
        assert_eq!(choose(ips.into_iter().rev()), Some(ips[3]));
    }
}
