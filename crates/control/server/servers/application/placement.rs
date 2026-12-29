//! Where an automatic server's machine comes from: the wake in flight, the machine it is assigned, and the
//! owner's own machines with room for it.

use std::sync::Arc;

use demand_protocol::container_memory_mb;
use voltrs::{Error, Result};

use super::{ServerService, WakeClaim};
use crate::app::now;
use crate::machines::application::MachineService;
use crate::machines::domain::{AUTO_DISK_GB, Load, MachineFacts, OwnMachine, best, stays, usable_mb};
use crate::servers::domain::{GameDirectory, Server, SettingsPart};

/// The machine an automatic server was last on, and whether it can start there now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Home {
    /// No machine yet, or a deleted one.
    None,
    /// It starts where it is. A cloud machine is the server's own and only sleeps.
    Stays,
    /// Servers running there leave no room, or the server may run only in the cloud.
    Full { machine_id: String, name: String },
    /// An own machine that is not connected.
    Offline { machine_id: String, name: String },
}

impl Home {
    /// The own machine the server has to leave to start.
    pub fn left(&self) -> Option<(&str, &str)> {
        match self {
            Self::Full { machine_id, name } | Self::Offline { machine_id, name } => Some((machine_id, name)),
            Self::None | Self::Stays => None,
        }
    }
}

impl ServerService {
    /// The machine must be the owner's.
    pub(super) async fn check_placement(&self, server: &Server, machines: &MachineService) -> Result<()> {
        let Some(machine_id) = &server.machine_id else { return Ok(()) };
        if !machines.get(machine_id).await?.is_some_and(|machine| machine.owner_id == server.owner_id) {
            return Err(Error::validation([("machine", "Choose one of your machines")]));
        }
        Ok(())
    }

    /// Claims the one wake a server may have in flight; `None` while another runs.
    pub fn claim_wake(&self, server_id: &str) -> Option<WakeClaim> {
        self.wakes.take(server_id)
    }

    /// Whether a wake of the server is in flight.
    pub fn waking(&self, server_id: &str) -> bool {
        self.wakes.held(server_id)
    }

    /// Whether a start must go through a wake: a machine the server's backup was never restored onto, or an
    /// automatic server that cannot start where it last was.
    pub async fn needs_placement(&self, server: &Server, machines: &MachineService) -> Result<bool> {
        if server.restore_pending && server.machine_id.is_some() {
            return Ok(true);
        }
        if !server.auto_placed {
            return Ok(false);
        }
        Ok(self.home(server, machines).await? != Home::Stays)
    }

    /// Where an automatic server was last, so it starts there again whenever it can.
    pub async fn home(&self, server: &Server, machines: &MachineService) -> Result<Home> {
        let Some(machine_id) = server.machine_id.as_deref() else { return Ok(Home::None) };
        if machines.is_cloud(machine_id).await? {
            return Ok(Home::Stays);
        }
        let Some(machine) = machines.get(machine_id).await? else { return Ok(Home::None) };
        if machines.live().outbound(machine_id).is_none() {
            return Ok(Home::Offline { machine_id: machine.id, name: machine.name });
        }
        let placed = self.servers.on_machine(machine_id).await?;
        if self.active(server, machine_id, machines) {
            return Ok(Home::Stays);
        }
        let others: Vec<&Server> = placed.iter().filter(|other| other.id != server.id).collect();
        let load = self.load(&others, machine_id, machines);
        let total = machine.facts.memory_mb();
        let room = total == 0 || stays(usable_mb(total, machine.facts.runtime), load.active_mb, server.memory_mb);
        if room && !server.auto_cloud {
            return Ok(Home::Stays);
        }
        Ok(Home::Full { machine_id: machine.id, name: machine.name })
    }

    /// The machine the server's data is on its way to, where its next start goes on: one a wake cut short had
    /// chosen, or its owner. Not an own machine once the server runs only in the cloud.
    pub async fn bound<'a>(&self, server: &'a Server, machines: &MachineService) -> Result<Option<&'a str>> {
        let Some(machine_id) = server.machine_id.as_deref().filter(|_| server.restore_pending) else {
            return Ok(None);
        };
        let goes_on =
            machines.exists(machine_id).await? && (!server.auto_cloud || machines.is_cloud(machine_id).await?);
        Ok(goes_on.then_some(machine_id))
    }

    /// Whether starting the server now would create a cloud machine, which its owner pays for.
    pub async fn needs_cloud(&self, server: &Server, machines: &MachineService) -> Result<bool> {
        if !self.needs_placement(server, machines).await? {
            return Ok(false);
        }
        if self.bound(server, machines).await?.is_some() {
            return Ok(false);
        }
        let own = self.own_candidates(server, machines).await?;
        let home = server.machine_id.as_deref();
        let others: Vec<OwnMachine> = own.into_iter().filter(|own| home != Some(own.machine_id.as_str())).collect();
        Ok(best(&others, server.memory_mb).is_none())
    }

    fn active(&self, server: &Server, machine_id: &str, machines: &MachineService) -> bool {
        let run = machines.live().server_run(machine_id, &server.id).flatten();
        run.is_some_and(|run| run.is_up())
    }

    fn load(&self, servers: &[&Server], machine_id: &str, machines: &MachineService) -> Load {
        let mut load = Load::default();
        for server in servers {
            let limit = container_memory_mb(server.memory_mb);
            load.reserved_mb = load.reserved_mb.saturating_add(limit);
            let running = self.active(server, machine_id, machines);
            if running {
                load.running_mb = load.running_mb.saturating_add(server.memory_mb);
            }
            if running || self.waking(&server.id) {
                load.active_mb = load.active_mb.saturating_add(limit);
            }
        }
        load
    }

    /// Whether giving the server's machine back may delete it: a cloud machine made for this automatic
    /// server that no other server uses.
    pub async fn owns_machine(&self, server: &Server, machine_id: &str, machines: &MachineService) -> Result<bool> {
        Ok(server.auto_placed && self.servers.count_on(machine_id).await? <= 1 && machines.is_cloud(machine_id).await?)
    }

    /// Records the machine a wake placed an automatic server on, marked as awaiting its restore; read fresh
    /// so other settings are kept.
    pub async fn assign(&self, server_id: &str, machine_id: &str) -> Result<Server> {
        let current = self.servers.get(server_id).await?.ok_or_else(Error::not_found)?;
        let placed =
            Server { machine_id: Some(machine_id.to_owned()), restore_pending: true, updated_at: now(), ..current };
        self.servers.update(&placed, SettingsPart::General).await?;
        Ok(placed)
    }

    /// The servers placed on the machine, whoever owns them.
    pub async fn placed_on(&self, machine_id: &str) -> Result<Vec<Server>> {
        self.servers.on_machine(machine_id).await
    }

    /// Servers whose wake ended before their backup was restored, as after a restart of the control plane.
    pub async fn restore_pending(&self) -> Result<Vec<Server>> {
        self.servers.restore_pending().await
    }

    /// Puts a server on `machine_id` without a restore: back on the machine it was leaving, whose files were never
    /// touched, or, for a new one, on its first.
    pub async fn return_home(&self, server_id: &str, machine_id: &str) -> Result<Server> {
        let current = self.servers.get(server_id).await?.ok_or_else(Error::not_found)?;
        let home =
            Server { machine_id: Some(machine_id.to_owned()), restore_pending: false, updated_at: now(), ..current };
        self.servers.update(&home, SettingsPart::General).await?;
        Ok(home)
    }

    /// Lets the games module say what an egg brings; set once.
    pub fn set_games(&self, games: Arc<dyn GameDirectory>) {
        let _ = self.games.set(games);
    }

    /// Whether the server's game runs on a machine with this processor.
    pub async fn fits(&self, server: &Server, facts: &MachineFacts) -> Result<bool> {
        if facts.runs(&server.image) {
            return Ok(true);
        }
        let Some(games) = self.games.get().filter(|_| facts.arm()) else { return Ok(false) };
        games.runs_on_arm(&server.egg_id).await
    }

    /// The disk a machine created for the server needs, in GB.
    pub async fn disk_gb(&self, server: &Server) -> Result<u32> {
        match self.games.get() {
            Some(games) => games.disk_gb(&server.egg_id).await,
            None => Ok(AUTO_DISK_GB),
        }
    }

    /// The own machine a new automatic server of `memory` MiB would start on now.
    pub async fn first_home(&self, owner_id: &str, memory: &str, machines: &MachineService) -> Result<Option<String>> {
        let Ok(memory_mb) = memory.trim().parse::<u32>() else { return Ok(None) };
        let own = self.own_capacity(owner_id, None, machines).await?;
        Ok(best(&own, memory_mb).map(|machine| machine.machine_id.clone()))
    }

    /// Clears the restore mark once the backup is on the new machine, or there was none to restore.
    pub async fn restored(&self, server_id: &str) -> Result<()> {
        let current = self.servers.get(server_id).await?.ok_or_else(Error::not_found)?;
        if !current.restore_pending {
            return Ok(());
        }
        self.servers.update(&Server { restore_pending: false, ..current }, SettingsPart::General).await
    }

    /// Forgets the machine of a released server, unless it was moved elsewhere meanwhile.
    pub async fn unassign(&self, server_id: &str, machine_id: &str) -> Result<()> {
        let current = self.servers.get(server_id).await?.ok_or_else(Error::not_found)?;
        if current.machine_id.as_deref() != Some(machine_id) {
            return Ok(());
        }
        let released = Server { machine_id: None, restore_pending: false, updated_at: now(), ..current };
        self.servers.update(&released, SettingsPart::General).await
    }

    /// The owner's own machines offered to automatic placement that are online, can run it and have its
    /// ports free, with how much memory each has left. None for one that runs only in the cloud.
    pub async fn own_candidates(&self, server: &Server, machines: &MachineService) -> Result<Vec<OwnMachine>> {
        self.own_capacity(&server.owner_id, Some(server), machines).await
    }

    /// As `own_candidates`; without a server, as the forms show it before one exists, no port is checked.
    pub async fn own_capacity(
        &self,
        owner_id: &str,
        server: Option<&Server>,
        machines: &MachineService,
    ) -> Result<Vec<OwnMachine>> {
        let mut candidates = Vec::new();
        if server.is_some_and(|server| server.auto_cloud) {
            return Ok(candidates);
        }
        for state in machines.placeable(owner_id).await? {
            let machine = state.machine;
            let placed = self.servers.on_machine(&machine.id).await?;
            let others: Vec<&Server> = placed.iter().filter(|other| server.is_none_or(|s| s.id != other.id)).collect();
            if let Some(server) = server
                && (!self.fits(server, &machine.facts).await?
                    || self.port_conflict(server, &machine.id).await?.is_some())
            {
                continue;
            }
            let load = self.load(&others, &machine.id, machines);
            let live = state.live.as_ref();
            let total = live.map_or(machine.facts.memory_bytes, |live| live.memory_total());
            let available = live.and_then(|live| live.last.as_ref()).map(|beat| beat.memory_available_bytes);
            let runtime = machine.facts.runtime;
            candidates.push(OwnMachine::measure(machine.id, machine.name, total, available, runtime, load));
        }
        Ok(candidates)
    }
}
