//! Which ports of a machine are taken, and which ones a new server gets.

use std::collections::HashSet;

use demand_eggs::Egg;
use voltrs::{Error, Result};

use super::{ServerService, variable_field};
use crate::machines::application::MachineService;
use crate::servers::domain::{PortSource, Server, ServerVariable, free_port, suggest_ports};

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

impl ServerService {
    /// Every port the servers placed on `machine_id` publish there.
    pub async fn ports_on(&self, machine_id: &str) -> Result<HashSet<u16>> {
        Ok(ports_of(&self.servers.on_machine(machine_id).await?))
    }

    /// The first port of `server` that another server or a bridge uses on `machine_id`.
    pub(super) async fn port_conflict(&self, server: &Server, machine_id: &str) -> Result<Option<PortConflict>> {
        let mut others = self.servers.on_machine(machine_id).await?;
        others.retain(|other| other.id != server.id);
        let taken = ports_of(&others);
        for (port, source) in server.ports() {
            let bridge = !taken.contains(&port);
            if !bridge || self.bridge_port_user(machine_id, port).await?.is_some() {
                return Ok(Some(PortConflict { port, source, bridge }));
            }
        }
        Ok(None)
    }

    /// The port a new server of the owner starts with, from `first` up: neither it nor the ports that follow it
    /// are used by their servers or by a bridge on their machines, so it fits wherever it is placed.
    pub async fn free_port(&self, owner_id: &str, egg: &Egg, first: u16, machines: &MachineService) -> Result<u16> {
        let mut taken = ports_of(&self.owned_by(owner_id).await?);
        let fleet = machines.owned_by(owner_id).await?;
        while let Some(port) = free_port(&egg.name, first, &taken) {
            let mut bridged = false;
            for state in &fleet {
                bridged = bridged || self.bridge_port_user(&state.machine.id, port).await?.is_some();
            }
            if !bridged {
                return Ok(port);
            }
            taken.insert(port);
        }
        Ok(first)
    }

    /// Values for the port variables of a new server on `port` that none of the owner's servers use.
    pub async fn suggest_ports(&self, owner_id: &str, egg: &Egg, port: u16) -> Result<Vec<ServerVariable>> {
        Ok(suggest_ports(egg, port, &ports_of(&self.owned_by(owner_id).await?)))
    }
}

fn ports_of(servers: &[Server]) -> HashSet<u16> {
    servers.iter().flat_map(|server| server.ports().into_keys()).collect()
}
