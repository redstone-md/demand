//! The servers the reconciler keeps records for, read from the servers, games and machines modules.

use std::net::IpAddr;
use std::time::Duration;

use async_trait::async_trait;
use voltrs::{AppHandle, Result};

use crate::domains::application::{ServerDirectory, Target, host_ip};
use crate::domains::domain::{publishable, srv_services};
use crate::games::Games;
use crate::machines::Machines;
use crate::servers::Servers;

/// Pages wait for this too.
const LOOKUP: Duration = Duration::from_secs(2);

pub struct AppDirectory {
    app: AppHandle,
}

impl AppDirectory {
    pub fn new(app: AppHandle) -> Self {
        Self { app }
    }
}

#[async_trait]
impl ServerDirectory for AppDirectory {
    async fn target(&self, server_id: &str) -> Result<Option<Target>> {
        let servers = &self.app.state::<Servers>().service;
        let Some(server) = servers.find(server_id).await? else { return Ok(None) };
        let egg = self.app.state::<Games>().catalog.egg(&server.egg_id).await?;
        let services = egg.as_ref().map(srv_services).unwrap_or_default();
        let mut address = servers.public_address(&server, &self.app.state::<Machines>().service).await?;
        // An entrance beside the panel, or one the owner named, is known by its name.
        if let Some(address) = &mut address
            && let Some(name) = address.host.as_deref().filter(|host| host_ip(host).is_none())
            && let Some(ip) = lookup(name).await
        {
            address.host = Some(ip.to_string());
        }
        Ok(Some(Target { owner_id: server.owner_id, address, services }))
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
