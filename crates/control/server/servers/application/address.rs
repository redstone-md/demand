//! A server's public address: its machine's for now; bridges will answer first for servers behind one. Other
//! modules, such as DNS records that follow a server, read it here instead of asking machines themselves.

use voltrs::Result;

use super::ServerService;
use crate::machines::application::MachineService;
use crate::servers::domain::{PublicAddress, Server};

impl ServerService {
    /// Where players connect: the address its machine connects to the gateway from. `None` for a server
    /// without a machine.
    pub async fn public_address(&self, server: &Server, machines: &MachineService) -> Result<Option<PublicAddress>> {
        let Some(machine_id) = server.machine_id.as_deref() else { return Ok(None) };
        let host =
            machines.live().status(machine_id).and_then(|status| status.address).map(|address| address.to_string());
        Ok(Some(PublicAddress { host, port: server.port, bridged: false }))
    }
}
