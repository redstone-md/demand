//! A server's public address: its bridge's when it has one, else its machine's. Other modules, such as DNS
//! records that follow a server, read it here instead of asking machines and bridges themselves.

use std::collections::HashSet;
use std::sync::Arc;

use voltrs::Result;

use super::ServerService;
use crate::machines::application::MachineService;
use crate::servers::domain::{BridgeDirectory, HomeBook, PublicAddress, Server};

impl ServerService {
    /// Lets bridges stand in front of servers; set once by the bridges module.
    pub fn set_bridges(&self, bridges: Arc<dyn BridgeDirectory>) {
        let _ = self.bridges.set(bridges);
    }

    /// Lets moves count the homes of servers; set once by the moves module.
    pub fn set_home_book(&self, homes: Arc<dyn HomeBook>) {
        let _ = self.homes.set(homes);
    }

    /// The epoch of the server's home; 0 without a home book, which agents take for any.
    pub(super) async fn epoch(&self, server_id: &str) -> Result<u64> {
        match self.homes.get() {
            Some(homes) => homes.epoch(server_id).await,
            None => Ok(0),
        }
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

    /// The ports of the server that the entrance on its machine answers on.
    pub(super) async fn fronted_ports(&self, server: &Server) -> Result<Vec<u32>> {
        let Some(bridges) = self.bridges.get() else { return Ok(Vec::new()) };
        Ok(bridges.fronted_ports(server).await?.into_iter().map(u32::from).collect())
    }

    /// Whether the server can reach Steam from its bridge's address, on another machine.
    pub(super) async fn leaves_through_bridge(&self, server: &Server) -> Result<bool> {
        match self.bridges.get() {
            Some(bridges) => bridges.leads_out(server).await,
            None => Ok(false),
        }
    }

    /// The ports in use at the owner's entrance; none without one.
    pub(super) async fn entrance_ports(&self, owner_id: &str) -> Result<HashSet<u16>> {
        match self.bridges.get() {
            Some(bridges) => bridges.entrance_ports(owner_id).await,
            None => Ok(HashSet::new()),
        }
    }

    /// The ports bridges hold on `machine_id`, without the ones `server` may share there.
    pub(super) async fn bridge_ports(&self, machine_id: &str, server: Option<&Server>) -> Result<Vec<u16>> {
        match self.bridges.get() {
            Some(bridges) => bridges.bridge_ports(machine_id, server).await,
            None => Ok(Vec::new()),
        }
    }
}
