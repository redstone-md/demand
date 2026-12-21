//! A server's public address: its bridge's when it has one, else its machine's. Other modules, such as DNS
//! records that follow a server, read it here instead of asking machines and bridges themselves.

use std::collections::HashSet;
use std::sync::Arc;

use voltrs::Result;

use super::ServerService;
use crate::machines::application::MachineService;
use crate::servers::domain::{BridgeDirectory, PublicAddress, Server};

impl ServerService {
    /// Lets bridges stand in front of servers; set once by the bridges module.
    pub fn set_bridges(&self, bridges: Arc<dyn BridgeDirectory>) {
        let _ = self.bridges.set(bridges);
    }

    /// Where players connect: the bridge if the server has one, else the address its machine connects to
    /// the gateway from. `None` for a server without a machine and without a bridge.
    pub async fn public_address(&self, server: &Server, machines: &MachineService) -> Result<Option<PublicAddress>> {
        if let Some(bridges) = self.bridges.get()
            && let Some(address) = bridges.bridge_address(server).await?
        {
            return Ok(Some(address));
        }
        let Some(machine_id) = server.machine_id.as_deref() else { return Ok(None) };
        let host = machines.address(machine_id).map(|address| address.to_string());
        Ok(Some(PublicAddress { host, port: server.port, bridged: false }))
    }

    /// The server that publishes `port` on `machine_id`, if any.
    pub async fn port_user(&self, machine_id: &str, port: u16) -> Result<Option<String>> {
        self.servers.port_user(machine_id, port).await
    }

    /// The ports of the servers placed on `machine_id`.
    pub async fn ports_on(&self, machine_id: &str) -> Result<HashSet<u16>> {
        Ok(self.servers.on_machine(machine_id).await?.into_iter().map(|server| server.port).collect())
    }

    /// The server whose bridge uses `port` on `machine_id`.
    pub(super) async fn bridge_port_user(&self, machine_id: &str, port: u16) -> Result<Option<String>> {
        match self.bridges.get() {
            Some(bridges) => bridges.bridge_port_user(machine_id, port).await,
            None => Ok(None),
        }
    }
}
