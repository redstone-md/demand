//! Bridges as the servers module sees them: a public address and the ports they hold.

use async_trait::async_trait;
use voltrs::Result;

use super::BridgeService;
use crate::servers::domain::{BridgeDirectory, PublicAddress, Server};

#[async_trait]
impl BridgeDirectory for BridgeService {
    async fn bridge_address(&self, server: &Server) -> Result<Option<PublicAddress>> {
        let Some(bridge) = self.bridges.get(&server.id).await? else { return Ok(None) };
        let host = self.bridge_host(&bridge)?;
        Ok(Some(PublicAddress { host, port: bridge.port, bridged: true }))
    }

    async fn bridge_port_user(&self, machine_id: &str, port: u16) -> Result<Option<String>> {
        self.bridges.port_user(machine_id, port).await
    }
}
