//! "Start when a player joins" as one switch: a bridge on the game's own machine, whose port is picked for the
//! owner. The Bridge form covers everything else, such as a bridge on another machine.

use std::collections::HashSet;

use voltrs::prelude::*;

use super::{BridgeDraft, BridgeService};
use crate::bridges::domain::{Bridge, GAMES_FROM, PLAYERS_FROM, first_free};
use crate::mail::Lang;
use crate::servers::domain::MIN_PORT;
use crate::servers::domain::Server;

const ELSEWHERE: &str = "This server has a bridge on another machine; change it under Bridge.";
const NOT_HERE: &str =
    "Only a server on one of your own machines can wait for players there; use a bridge on an always-on machine.";
const NO_PORT: &str = "No free port was found on the machine; set one under Bridge.";

/// Whether a player's join starts a sleeping server, and whether the switch can change that.
#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum JoinStart {
    /// The server's own machine waits for players.
    On,
    /// A bridge on another machine does.
    Bridged,
    /// Nothing starts it; the switch can be turned on.
    Off,
    /// As off, but its machine is offline, so nothing can be set up there now.
    MachineOffline,
    /// It has no machine that stays on: only a bridge on another machine could wait for players.
    NeedsBridge,
    /// Not a Minecraft Java server; the Bridge form has the protocols other games need.
    Unsupported,
}

impl BridgeService {
    /// Where the switch stands, for a server that is `java` or not.
    pub async fn join_start(&self, server: &Server, java: bool) -> Result<JoinStart> {
        if let Some(bridge) = self.bridges.get(&server.id).await? {
            if bridge.entrance {
                return Ok(if bridge.wakes { JoinStart::On } else { JoinStart::Off });
            }
            let here = server.machine_id.as_deref() == Some(&bridge.machine_id);
            return Ok(if here { JoinStart::On } else { JoinStart::Bridged });
        }
        if !java {
            return Ok(JoinStart::Unsupported);
        }
        let Some(machine_id) = self.waiting_machine(server).await? else { return Ok(JoinStart::NeedsBridge) };
        let online = self.machines()?.live().status(machine_id).is_some();
        Ok(if online { JoinStart::Off } else { JoinStart::MachineOffline })
    }

    /// The port the switch would open for players on the server's machine; `None` without such a machine.
    pub async fn join_port(&self, server: &Server) -> Result<Option<u16>> {
        if let Some(bridge) = self.bridges.get(&server.id).await?.filter(|bridge| bridge.entrance) {
            return Ok(Some(bridge.port));
        }
        let Some(machine_id) = self.waiting_machine(server).await? else { return Ok(None) };
        Ok(first_free(PLAYERS_FROM, &self.taken(machine_id).await?))
    }

    /// Turns the switch. `language` is what players read, kept from an existing bridge.
    pub async fn set_join_start(&self, server: &Server, on: bool, language: Lang) -> Result<Option<Bridge>> {
        let current = self.bridges.get(&server.id).await?;
        if let Some(bridge) = current {
            if bridge.entrance {
                let bridge = Bridge { wakes: on, ..bridge };
                self.bridges.save(&bridge).await?;
                self.push_bridges(&bridge.machine_id).await;
                return Ok(Some(bridge));
            }
            if server.machine_id.as_deref() != Some(&bridge.machine_id) {
                return Err(Error::bad_request(ELSEWHERE));
            }
            return if on { Ok(Some(bridge)) } else { self.configure(server, BridgeDraft::default()).await };
        }
        if !on {
            return Ok(None);
        }
        let machine_id = self.waiting_machine(server).await?.ok_or_else(|| Error::bad_request(NOT_HERE))?;
        let port = self.join_port(server).await?.ok_or_else(|| Error::bad_request(NO_PORT))?;
        self.configure(server, BridgeDraft::on(machine_id, port, language)).await
    }

    /// Whether a join may create a cloud machine for a server that has none. Counts from the next join on.
    pub async fn set_join_cloud(&self, server: &Server, on: bool) -> Result<()> {
        let Some(bridge) = self.bridges.get(&server.id).await?.filter(|bridge| bridge.wakes) else {
            return Err(Error::bad_request("Players do not start this server."));
        };
        self.bridges.save(&Bridge { create_machine: on, ..bridge }).await
    }

    /// The server moved from `previous` to another own machine: its switch goes with it, on the same port if
    /// that is free there. A bridge that must relay to a machine that sleeps stays where it is, and an address at
    /// the entrance always does.
    pub async fn follow_server(&self, server: &Server, previous: Option<&str>) {
        if let Err(error) = self.move_bridge(server, previous).await {
            // It stays where it is and relays from there.
            voltrs::log::warn(&format!("server {}: bridge not moved: {}", server.id, error.message()));
        }
    }

    async fn move_bridge(&self, server: &Server, previous: Option<&str>) -> Result<()> {
        let Some(bridge) = self.bridges.get(&server.id).await? else { return Ok(()) };
        if bridge.entrance {
            return Ok(());
        }
        let moved = previous == Some(bridge.machine_id.as_str()) && server.machine_id.as_deref() != previous;
        let Some(machine_id) = self.waiting_machine(server).await?.filter(|_| moved) else { return Ok(()) };
        let taken = self.taken(machine_id).await?;
        let port = Some(bridge.port).filter(|port| !taken.contains(port)).or_else(|| first_free(PLAYERS_FROM, &taken));
        let port = port.ok_or_else(|| Error::bad_request(NO_PORT))?;
        let draft = BridgeDraft {
            proxy_protocol: bridge.proxy_protocol,
            create_machine: bridge.create_machine,
            ..BridgeDraft::on(machine_id, port, bridge.language)
        };
        self.configure(server, draft).await.map(|_| ())
    }

    /// For a new server that waits for players on `public`: the port its game listens on instead, out of the
    /// way of the ports owners choose. `None` when the machine cannot wait for players.
    pub async fn port_behind(&self, owner_id: &str, machine_id: &str, public: u16) -> Result<Option<u16>> {
        let machines = self.machines()?;
        let owned = machines.get(machine_id).await?.is_some_and(|machine| machine.owner_id == owner_id);
        if !owned
            || public < MIN_PORT
            || machines.live().status(machine_id).is_none()
            || machines.is_cloud(machine_id).await?
        {
            return Ok(None);
        }
        let mut taken = self.taken(machine_id).await?;
        // A port in use is refused by the server's own checks, which name its user.
        Ok(if taken.insert(public) { first_free(GAMES_FROM, &taken) } else { None })
    }

    /// Puts a new server behind `public`, with its game already on the port `port_behind` gave.
    pub async fn wait_on(&self, server: &Server, public: u16, language: Lang) -> Result<()> {
        let machine_id = server.machine_id.as_deref().ok_or_else(|| Error::bad_request(NOT_HERE))?;
        self.configure(server, BridgeDraft::on(machine_id, public, language)).await.map(|_| ())
    }

    /// The server's machine if it stays on between sessions: an own one. A cloud machine sleeps with its server.
    /// When an automatic server moves to another own machine, its bridge follows.
    async fn waiting_machine<'a>(&self, server: &'a Server) -> Result<Option<&'a str>> {
        let Some(machine_id) = server.machine_id.as_deref() else { return Ok(None) };
        Ok((!self.machines()?.is_cloud(machine_id).await?).then_some(machine_id))
    }

    /// Every port games and bridges use on the machine, and the one game machines dial.
    async fn taken(&self, machine_id: &str) -> Result<HashSet<u16>> {
        let mut taken = self.servers()?.ports_on(machine_id).await?;
        taken.extend(self.ports_at(machine_id, None).await?);
        taken.insert(self.tunnel_port);
        Ok(taken)
    }
}
