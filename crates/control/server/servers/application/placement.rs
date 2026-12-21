//! Where an automatic server's machine comes from: the wake in flight, the machine it is assigned, and the
//! owner's own machines with room for it.

use demand_protocol::container_memory_mb;
use voltrs::{Error, Result};

use super::{ServerService, WakeClaim};
use crate::app::now;
use crate::machines::application::MachineService;
use crate::machines::domain::{OwnMachine, RunPhase};
use crate::servers::domain::{Server, SettingsPart};

impl ServerService {
    /// Claims the one wake a server may have in flight; `None` while another runs.
    pub fn claim_wake(&self, server_id: &str) -> Option<WakeClaim> {
        self.wakes.take(server_id)
    }

    /// Whether a wake of the server is in flight.
    pub fn waking(&self, server_id: &str) -> bool {
        self.wakes.held(server_id)
    }

    /// Whether a start must go through a wake: a machine the server's backup was never restored onto, or an
    /// automatic server with no machine or a deleted one.
    pub async fn needs_placement(&self, server: &Server, machines: &MachineService) -> Result<bool> {
        if server.restore_pending && server.machine_id.is_some() {
            return Ok(true);
        }
        if !server.auto_placed {
            return Ok(false);
        }
        match server.machine_id.as_deref() {
            None => Ok(true),
            Some(machine_id) => Ok(!machines.exists(machine_id).await?),
        }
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

    /// The owner's own machines offered to automatic placement that are online and have the server's port
    /// free, with how much memory each has left.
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
        for state in machines.placeable(owner_id).await? {
            let machine = state.machine;
            let placed = self.servers.on_machine(&machine.id).await?;
            let others: Vec<&Server> = placed.iter().filter(|other| server.is_none_or(|s| s.id != other.id)).collect();
            if let Some(server) = server
                && (others.iter().any(|other| other.port == server.port)
                    || self.bridge_port_user(&machine.id, server.port).await?.is_some())
            {
                continue;
            }
            let active = |other: &&&Server| {
                let run = machines.live().server_run(&machine.id, &other.id).flatten();
                run.is_some_and(|run| !matches!(run.phase, RunPhase::Offline | RunPhase::Failed))
            };
            let reserved = others.iter().map(|other| container_memory_mb(other.memory_mb)).sum();
            // Their raw memory, not their limit: what a game uses of its headroom counts as overhead, which errs on
            // the safe side.
            let running = others.iter().filter(active).map(|other| other.memory_mb).sum();
            let live = state.live.as_ref();
            let total = live.map_or(machine.facts.memory_bytes, |live| live.memory_total());
            let available = live.and_then(|live| live.last.as_ref()).map(|beat| beat.memory_available_bytes);
            candidates.push(OwnMachine::measure(machine.id, machine.name, total, available, reserved, running));
        }
        Ok(candidates)
    }
}
