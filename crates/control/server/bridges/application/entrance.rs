//! The entrance as an owner uses it: which machine it is, and giving a server its lifelong address there.

use std::collections::BTreeSet;

use demand_protocol::v1::Feature;
use voltrs::{Error, Result};

use super::BridgeService;
use crate::app::now;
use crate::bridges::domain::{
    Bridge, BridgeTransport, DEFAULT_LINKS, Entrance, PLAYERS_FROM, WaitingRoom, WakeList, first_free, is_public,
};
use crate::machines::domain::Machine;
use crate::mail::Lang;
use crate::servers::domain::Server;

const OUTDATED: &str = "Update the agent on this machine first: this version cannot be an entrance.";
const CLOUD: &str = "A cloud machine sleeps with its server; choose one that is always on.";
const RUNNING: &str = "Stop the server first: its game takes the port over at its next start.";
const NO_ENTRANCE: &str = "Choose an entrance under Machines first.";
const NO_PORT: &str = "No free port was found on the entrance.";

/// What a server gets at the entrance.
#[derive(Clone, Copy, Debug)]
pub struct Front {
    /// Minecraft Java, which only a player's login wakes; other games start at the first packet.
    pub java: bool,
    pub wakes: bool,
    pub language: Lang,
}

impl BridgeService {
    /// The machine where the owner's servers get their addresses: the one they chose, else the only one that is
    /// certainly right, which runs beside a panel the internet reaches.
    pub async fn entrance_of(&self, owner_id: &str) -> Result<Option<Machine>> {
        let known = self.entrances.entrances_of(owner_id).await?;
        let machines = self.machines()?;
        if let Some(open) = known.iter().find(|entrance| entrance.open) {
            let machine = machines.get(&open.machine_id).await?;
            return Ok(machine.filter(|machine| machine.owner_id == owner_id));
        }
        if !is_public(&self.panel_host) {
            return Ok(None);
        }
        let mut beside = Vec::new();
        for state in machines.owned_by(owner_id).await? {
            let id = &state.machine.id;
            if state.live.is_some()
                && state.machine.facts.beside_panel
                && !known.iter().any(|entrance| &entrance.machine_id == id)
                && !machines.lacks(id, Feature::FrontDoor)
            {
                beside.push(state.machine);
            }
        }
        // Two that both claim to be here are containers or virtual machines: the owner has to say which.
        Ok(if beside.len() == 1 { beside.pop() } else { None })
    }

    /// Opens or closes the machine as the owner's entrance. Servers keep the addresses they have.
    pub async fn set_entrance(&self, machine: &Machine, open: bool, public_host: &str) -> Result<()> {
        let machines = self.machines()?;
        if open && machines.is_cloud(&machine.id).await? {
            return Err(Error::bad_request(CLOUD));
        }
        if open && machines.live().status(&machine.id).is_none() {
            return Err(Error::bad_request("This machine is offline: start its agent first"));
        }
        if open && machines.lacks(&machine.id, Feature::FrontDoor) {
            return Err(Error::bad_request(OUTDATED));
        }
        let entrance = Entrance {
            machine_id: machine.id.clone(),
            owner_id: machine.owner_id.clone(),
            open,
            public_host: super::settings::public_host(public_host)?,
        };
        self.entrances.save_entrance(&entrance).await?;
        // A changed name is also what game machines dial.
        for bridge in self.bridges.on_machine(&machine.id).await? {
            self.server_changed(&bridge.server_id, None).await?;
        }
        Ok(())
    }

    /// What the owner said about the machine as an entrance.
    pub async fn entrance(&self, machine_id: &str) -> Result<Option<Entrance>> {
        self.entrances.entrance(machine_id).await
    }

    /// How many servers have their address at the machine.
    pub async fn fronts(&self, machine_id: &str) -> Result<usize> {
        Ok(self.bridges.on_machine(machine_id).await?.iter().filter(|bridge| bridge.entrance).count())
    }

    /// The name or address players reach `machine_id` at, for addresses at the entrance.
    pub async fn entrance_host(&self, machine_id: &str) -> Result<Option<String>> {
        if let Some(host) = self.entrances.entrance(machine_id).await?.and_then(|entrance| entrance.public_host) {
            return Ok(Some(host));
        }
        let machines = self.machines()?;
        // Seen from here, a machine beside the panel has an address only this machine knows.
        let beside = machines.get(machine_id).await?.is_some_and(|machine| machine.facts.beside_panel);
        if beside && is_public(&self.panel_host) {
            return Ok(Some(self.panel_host.clone()));
        }
        Ok(machines.address(machine_id).map(|address| address.to_string()))
    }

    /// The port the server would have at `entrance`: the one players use already if that is free there, so the
    /// address changes as little as it can.
    pub async fn entrance_port(&self, server: &Server, entrance: &str) -> Result<u16> {
        let bridge = self.bridges.get(&server.id).await?;
        let mut taken = self.others(server, entrance).await?;
        // The game's own number stays free for it: games tell their players the port they listen on.
        let here = bridge.filter(|bridge| bridge.machine_id == entrance).map(|bridge| bridge.port);
        for port in here.into_iter().chain([server.port]) {
            if !taken.contains(&port) {
                return Ok(port);
            }
        }
        taken.insert(server.port);
        taken.extend(server.extra_ports());
        first_free(PLAYERS_FROM, &taken).ok_or_else(|| Error::bad_request(NO_PORT))
    }

    /// Gives the server its address at the owner's entrance; `None` while there is no entrance.
    pub async fn front(&self, server: &Server, front: Front) -> Result<Option<Bridge>> {
        let Some(entrance) = self.entrance_of(&server.owner_id).await? else { return Ok(None) };
        let previous = self.bridges.get(&server.id).await?;
        self.not_an_extra(&server.id, &entrance.id).await?;
        let bridge = Bridge {
            server_id: server.id.clone(),
            port: self.entrance_port(server, &entrance.id).await?,
            transport: if front.java { BridgeTransport::Tcp } else { BridgeTransport::TcpUdp },
            links: previous.as_ref().map_or(DEFAULT_LINKS, |bridge| bridge.links),
            proxy_protocol: previous.as_ref().is_some_and(|bridge| bridge.proxy_protocol),
            create_machine: previous.as_ref().is_some_and(|bridge| bridge.create_machine),
            public_host: None,
            language: front.language,
            start_seconds: previous.as_ref().map_or(0, |bridge| bridge.start_seconds),
            // A saved bridge keeps its own.
            waiting_room: WaitingRoom::default(),
            wake_list: WakeList::default(),
            entrance: true,
            extra: None,
            countries: Vec::new(),
            wakes: front.wakes,
            updated_at: now(),
            machine_id: entrance.id,
        };
        self.bridges.save(&bridge).await?;
        if let Some(old) = previous.filter(|old| old.machine_id != bridge.machine_id) {
            self.push_bridges(&old.machine_id).await;
        }
        self.server_changed(&server.id, None).await?;
        Ok(Some(bridge))
    }

    /// As `front`, for a server that already has an address: its owner asked for it.
    pub async fn move_to_entrance(&self, server: &Server, front: Front) -> Result<Bridge> {
        self.front(server, front).await?.ok_or_else(|| Error::bad_request(NO_ENTRANCE))
    }

    /// Takes the server's address at the entrance away; players use its machine's again.
    pub async fn leave_entrance(&self, server: &Server) -> Result<()> {
        let Some(bridge) = self.bridges.get(&server.id).await?.filter(|bridge| bridge.entrance) else {
            return Ok(());
        };
        let machines = self.machines()?;
        let up = self.servers()?.run(server, &machines).await?.is_some_and(|run| run.is_up());
        if up && server.machine_id.as_deref() == Some(&bridge.machine_id) {
            return Err(Error::conflict(RUNNING));
        }
        self.configure(server, super::BridgeDraft::default()).await.map(|_| ())
    }

    /// The server's port changed: its address at the entrance has the same number again, if it had.
    pub async fn follow_port(&self, before: &Server, server: &Server) -> Result<()> {
        let Some(bridge) = self.bridges.get(&server.id).await? else { return Ok(()) };
        if !bridge.entrance || before.port == server.port || bridge.port != before.port {
            return Ok(());
        }
        let taken = self.others(server, &bridge.machine_id).await?;
        if !taken.contains(&server.port) {
            self.bridges.save(&Bridge { port: server.port, updated_at: now(), ..bridge }).await?;
        }
        Ok(())
    }

    /// The game's ports beside its own that `bridge` carries, on the same numbers: games tell their players those.
    pub(super) async fn carried(&self, bridge: &Bridge, server: &Server) -> Result<BTreeSet<u16>> {
        // On the game's own machine an ordinary bridge leaves them to the game.
        if !bridge.entrance && server.machine_id.as_deref() == Some(&bridge.machine_id) {
            return Ok(BTreeSet::new());
        }
        let mut extra = server.extra_ports();
        if !extra.is_empty() {
            let taken = self.others(server, &bridge.machine_id).await?;
            extra.retain(|port| *port != bridge.port && !taken.contains(port));
        }
        Ok(extra)
    }

    /// Refuses to open `port` for `server`, which does not have it yet, when a bridge that would carry it has it in use.
    pub async fn check_carries(&self, server: &Server, port: u16) -> Result<()> {
        for bridge in self.bridges.of_server(&server.id).await? {
            let here = !bridge.entrance && server.machine_id.as_deref() == Some(&bridge.machine_id);
            let taken = !here
                && (self.others(server, &bridge.machine_id).await?.contains(&port)
                    || self.opened(server, &bridge.machine_id, port).await?.is_some());
            if bridge.port == port || taken {
                return Err(Error::validation([("port", format!("A bridge of the server already uses port {port}"))]));
            }
        }
        Ok(())
    }
}
