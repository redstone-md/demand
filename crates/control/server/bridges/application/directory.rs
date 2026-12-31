//! Bridges as the servers module sees them: a public address and the ports they hold.

use std::collections::HashSet;

use async_trait::async_trait;
use demand_protocol::v1::Feature;
use voltrs::Result;

use super::BridgeService;
use crate::bridges::domain::Bridge;
use crate::servers::domain::{BridgeDirectory, PublicAddress, Server};

#[async_trait]
impl BridgeDirectory for BridgeService {
    async fn bridge_address(&self, server: &Server) -> Result<Option<PublicAddress>> {
        let Some(bridge) = self.bridges.get(&server.id).await? else { return Ok(None) };
        let host = self.bridge_host(&bridge).await?;
        Ok(Some(PublicAddress { host, port: bridge.port, bridged: true }))
    }

    async fn bridge_ports(&self, machine_id: &str, server: Option<&Server>) -> Result<Vec<u16>> {
        // At the entrance a game shares its ports with its own bridge.
        let own = match server {
            Some(server) => self.bridge_at(&server.id, machine_id).await?.filter(|bridge| bridge.entrance),
            None => None,
        };
        Ok(self.ports_at(machine_id, own.map(|bridge| bridge.server_id).as_deref()).await?.into_iter().collect())
    }

    async fn entrance_ports(&self, owner_id: &str) -> Result<HashSet<u16>> {
        match self.entrance_of(owner_id).await? {
            Some(entrance) => self.held(&entrance.id, None).await,
            None => Ok(HashSet::new()),
        }
    }

    async fn fronted_ports(&self, server: &Server) -> Result<Vec<u16>> {
        let Some(machine_id) = server.machine_id.as_deref() else { return Ok(Vec::new()) };
        let bridge = self.bridge_at(&server.id, machine_id).await?;
        let Some(bridge) = bridge.filter(|bridge| bridge.entrance) else { return Ok(Vec::new()) };
        let carried = self.carried(&bridge, server).await?;
        Ok(std::iter::once(server.port).chain(carried).collect())
    }

    async fn leads_out(&self, server: &Server) -> Result<bool> {
        let elsewhere = |bridge: &Bridge| server.machine_id.as_deref() != Some(&bridge.machine_id);
        let Some(bridge) = self.bridges.get(&server.id).await?.filter(elsewhere) else { return Ok(false) };
        Ok(self.machines()?.has(&bridge.machine_id, Feature::SteamExit))
    }
}

impl BridgeService {
    /// The server's bridge on the machine; there is at most one.
    pub(super) async fn bridge_at(&self, server_id: &str, machine_id: &str) -> Result<Option<Bridge>> {
        Ok(self.bridges.of_server(server_id).await?.into_iter().find(|bridge| bridge.machine_id == machine_id))
    }

    /// The ports bridges hold on the machine, without those of server `except`.
    pub(super) async fn ports_at(&self, machine_id: &str, except: Option<&str>) -> Result<HashSet<u16>> {
        let mut ports = HashSet::new();
        for bridge in self.bridges.on_machine(machine_id).await? {
            if except == Some(bridge.server_id.as_str()) {
                continue;
            }
            ports.insert(bridge.port);
            // For life, so another game cannot take one while this one is away.
            if bridge.entrance
                && let Some(server) = self.servers()?.find(&bridge.server_id).await?
            {
                ports.extend(server.extra_ports());
            }
        }
        Ok(ports)
    }

    /// Why no bridge of `server` can have `port` on the machine for a number its owner or another one's opened: every
    /// bridge carries those, and only one can listen.
    pub(super) async fn opened(&self, server: &Server, machine_id: &str, port: u16) -> Result<Option<String>> {
        if server.own_ports.iter().any(|own| own.port == port) {
            return Ok(Some(format!("The server already has port {port}")));
        }
        for bridge in self.bridges.on_machine(machine_id).await? {
            if bridge.server_id != server.id
                && let Some(other) = self.servers()?.find(&bridge.server_id).await?
                && other.extra_ports().contains(&port)
            {
                return Ok(Some("Another bridge on this machine uses this port".into()));
            }
        }
        Ok(None)
    }

    /// Every port of the machine that something else than `server` holds.
    pub(super) async fn others(&self, server: &Server, machine_id: &str) -> Result<HashSet<u16>> {
        self.held(machine_id, Some(&server.id)).await
    }

    /// Every port of the machine in use, without those of server `except`.
    async fn held(&self, machine_id: &str, except: Option<&str>) -> Result<HashSet<u16>> {
        let mut taken = self.ports_at(machine_id, except).await?;
        for other in self.servers()?.placed_on(machine_id).await? {
            if except != Some(other.id.as_str()) {
                taken.extend(other.ports().into_keys());
            }
        }
        taken.insert(self.tunnel_port);
        Ok(taken)
    }
}
