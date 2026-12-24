//! Which ports of a machine are taken, and which ones a new server gets.

use std::collections::HashSet;

use voltrs::{Error, Result};

use super::{ServerService, variable_field};
use crate::machines::application::MachineService;
use crate::servers::domain::{PortSource, Server};

/// A port of a server that something else on the machine uses.
pub(super) struct PortConflict {
    port: u16,
    source: PortSource,
    bridge: bool,
}

impl PortConflict {
    /// The error under the field that sets the port. The general form shows no game settings, so there it is
    /// always the server's port.
    pub fn error(self, game_settings: bool) -> Error {
        let user = if self.bridge { "A bridge" } else { "Another server" };
        let field = match self.source {
            PortSource::Variable(env) if game_settings => variable_field(&env),
            _ => "port".into(),
        };
        Error::validation([(field, format!("{user} on this machine uses port {}", self.port))])
    }
}

/// Refuses a published port with the number of one for administration. `game_settings` as for [`PortConflict`].
pub(super) fn keep_private(server: &Server, game_settings: bool) -> Result<()> {
    let Some((port, env)) = server.exposed() else { return Ok(()) };
    let field = if game_settings { variable_field(env) } else { "port".into() };
    Err(Error::validation([(field, format!("Port {port} is the game's administration port; choose another"))]))
}

impl ServerService {
    /// Every port the servers placed on `machine_id` publish there.
    pub async fn ports_on(&self, machine_id: &str) -> Result<HashSet<u16>> {
        Ok(ports_of(&self.servers.on_machine(machine_id).await?))
    }

    /// The first port of `server` that another server or a bridge uses on `machine_id`.
    pub(super) async fn port_conflict(&self, server: &Server, machine_id: &str) -> Result<Option<PortConflict>> {
        let mut others = self.servers.on_machine(machine_id).await?;
        others.retain(|other| other.id != server.id);
        let (taken, bridged) = (ports_of(&others), self.bridge_ports(machine_id, Some(server)).await?);
        Ok(server.ports().into_iter().find_map(|(port, source)| {
            let bridge = !taken.contains(&port);
            (!bridge || bridged.contains(&port)).then_some(PortConflict { port, source, bridge })
        }))
    }

    /// Every port the owner's servers use, wherever they run, and the bridges on their machines: a new server
    /// that avoids them fits wherever it is placed.
    pub async fn taken_ports(&self, owner_id: &str, machines: &MachineService) -> Result<HashSet<u16>> {
        let mut taken = ports_of(&self.owned_by(owner_id).await?);
        for state in machines.owned_by(owner_id).await? {
            taken.extend(self.bridge_ports(&state.machine.id, None).await?);
        }
        Ok(taken)
    }
}

fn ports_of(servers: &[Server]) -> HashSet<u16> {
    servers.iter().flat_map(|server| server.ports().into_keys()).collect()
}
