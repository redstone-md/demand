//! Which ports of a machine are taken, and which ones a new server gets.

use std::collections::{BTreeMap, HashSet};

use demand_eggs::Egg;
use voltrs::{Error, Result};

use super::settings::DEFAULT_PORT;
use super::{ServerService, variable_field};
use crate::games::guide;
use crate::machines::application::MachineService;
use crate::servers::domain::{PortSource, Server, ServerVariable, free_port, suggest_ports};

/// The ports the form of a new server starts with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewPorts {
    pub port: u16,
    pub variables: Vec<ServerVariable>,
}

impl NewPorts {
    /// The game's usual ports, or the next ones where something in `taken` holds them.
    fn of(egg: &Egg, taken: &HashSet<u16>) -> Self {
        let usual = guide(&egg.id.to_string()).port.unwrap_or(DEFAULT_PORT);
        let port = free_port(egg, usual, taken).unwrap_or(usual);
        Self { port, variables: suggest_ports(egg, port, taken) }
    }

    /// Puts `other`'s ports into a form that showed these and whose owner did not change the server's port. It
    /// stays when a port the owner did change needs the number.
    pub fn replace(&self, other: &Self, port: &mut String, fields: &mut BTreeMap<String, String>) {
        let wanted = other.port.to_string();
        if port.trim() != self.port.to_string() {
            return;
        }
        let mut moved = fields.clone();
        for new in &other.variables {
            let old = self.variables.iter().find(|old| old.env == new.env);
            if let (Some(old), Some(value)) = (old, moved.get_mut(&variable_field(&new.env)))
                && *value == old.value
            {
                value.clone_from(&new.value);
            }
        }
        if !moved.iter().any(|(field, value)| field.ends_with("PORT") && value.trim() == wanted) {
            (*port, *fields) = (wanted, moved);
        }
    }
}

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

    /// The ports for a new server of `egg`; `cloud` as for [`Self::taken_ports`].
    pub async fn new_ports(&self, owner: &str, egg: &Egg, machines: &MachineService, cloud: bool) -> Result<NewPorts> {
        Ok(NewPorts::of(egg, &self.taken_ports(owner, machines, cloud).await?))
    }

    /// The ports a new server has to leave alone. `cloud` is for one that only runs in the cloud: its machine is
    /// its own, so only the entrance, which it shares, can hold any. Elsewhere those are the ports of all the
    /// owner's servers and of the bridges on their machines: a server that avoids them fits wherever it is placed.
    pub async fn taken_ports(&self, owner_id: &str, machines: &MachineService, cloud: bool) -> Result<HashSet<u16>> {
        if cloud {
            return self.entrance_ports(owner_id).await;
        }
        // The panel holds these where it runs, as `deploy/compose.yaml` publishes them.
        let mut taken = HashSet::from([8080, 8443]);
        taken.extend(ports_of(&self.owned_by(owner_id).await?));
        for state in machines.owned_by(owner_id).await? {
            taken.extend(self.bridge_ports(&state.machine.id, None).await?);
        }
        Ok(taken)
    }
}

fn ports_of(servers: &[Server]) -> HashSet<u16> {
    servers.iter().flat_map(|server| server.ports().into_keys()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::games::infrastructure::BUILTIN_EGGS;

    #[test]
    fn a_port_the_game_uses_inside_its_container_is_not_suggested() {
        let egg = |name: &str| BUILTIN_EGGS.iter().filter_map(|e| Egg::parse(e).ok()).find(|e| e.name == name).unwrap();
        assert_eq!(NewPorts::of(&egg("Risk of Rain 2"), &HashSet::from([27015])).port, 27018);
        assert_eq!(NewPorts::of(&egg("Don't Starve Together"), &HashSet::from([10999])).port, 11002);
    }

    #[test]
    fn no_game_has_another_use_for_its_usual_port() {
        for egg in BUILTIN_EGGS.iter().filter_map(|egg| Egg::parse(egg).ok()) {
            let Some(usual) = guide(&egg.id.to_string()).port else { continue };
            assert_eq!(NewPorts::of(&egg, &HashSet::new()).port, usual, "{}", egg.name);
        }
    }

    #[test]
    fn a_game_gets_its_usual_ports_unless_something_holds_them() {
        let rust = BUILTIN_EGGS.iter().filter_map(|egg| Egg::parse(egg).ok()).find(|egg| egg.name == "Rust").unwrap();
        let query = |ports: &NewPorts| ports.variables.iter().find(|v| v.env == "QUERY_PORT").unwrap().value.clone();
        let usual = NewPorts::of(&rust, &HashSet::new());
        assert_eq!((usual.port, query(&usual).as_str()), (28015, "27017"));
        let second = NewPorts::of(&rust, &HashSet::from([28015, 27017]));
        assert_eq!((second.port, query(&second).as_str()), (28017, "27018"), "past the RCON port");

        let field = variable_field("QUERY_PORT");
        let (mut port, mut fields) = (second.port.to_string(), BTreeMap::from([(field.clone(), query(&second))]));
        second.replace(&usual, &mut port, &mut fields);
        assert_eq!((port.as_str(), fields[&field].as_str()), ("28015", "27017"));

        let mut typed = "30000".to_owned();
        second.replace(&usual, &mut typed, &mut fields);
        assert_eq!(typed, "30000", "the owner's own choice stays");

        let mut kept = second.port.to_string();
        fields.insert(variable_field("RCON_PORT"), "28015".into());
        second.replace(&usual, &mut kept, &mut fields);
        assert_eq!(kept, second.port.to_string(), "the console port has the number");
    }
}
