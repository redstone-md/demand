//! The owner's machines as automatic placement sees them: own machines offered to it, machines Demand
//! powers, and waiting for a new machine's agent.

use std::time::Duration;

use voltrs::{Error, Result};

use super::{MachineService, MachineState};
use crate::access::domain::Actor;

/// How often a wait looks for the agent.
const POLL: Duration = Duration::from_secs(2);

impl MachineService {
    /// Whether automatic placement may have somewhere to put a server of the owner: a cloud account, or one
    /// of their own machines offered to it, online or not.
    pub async fn can_place(&self, owner_id: &str) -> Result<bool> {
        if self.can_provision(owner_id).await? {
            return Ok(true);
        }
        for machine in self.machines.list(owner_id).await? {
            if machine.auto_placement && machine.facts.hosts() && !self.is_cloud(&machine.id).await? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Whether a server of the owner could start somewhere else than on machine `from`.
    pub async fn can_move(&self, owner_id: &str, from: &str) -> Result<bool> {
        Ok(self.can_provision(owner_id).await?
            || self.placeable(owner_id).await?.iter().any(|state| state.machine.id != from))
    }

    /// The owner's own machines that may take an automatic server now: offered, online, able to run servers,
    /// and not a cloud machine, which Demand creates and deletes itself.
    pub async fn placeable(&self, owner_id: &str) -> Result<Vec<MachineState>> {
        let mut placeable = self.offered(owner_id).await?;
        placeable.retain(|state| state.machine.facts.hosts());
        Ok(placeable)
    }

    /// As `placeable`, with the machines that cannot run servers.
    pub async fn offered(&self, owner_id: &str) -> Result<Vec<MachineState>> {
        let mut offered = Vec::new();
        for state in self.owned_by(owner_id).await? {
            if state.machine.auto_placement && state.live.is_some() && !self.is_cloud(&state.machine.id).await? {
                offered.push(state);
            }
        }
        Ok(offered)
    }

    /// Offers the machine to automatic placement, or takes it back. Servers already placed there stay.
    pub async fn set_auto_placement(&self, actor: &Actor, id: &str, on: bool) -> Result<()> {
        let machine = self.authorize(actor, id).await?.machine;
        if on && self.is_cloud(&machine.id).await? {
            return Err(Error::bad_request(
                "Demand creates and deletes cloud machines itself; offer your own machines.",
            ));
        }
        self.machines.set_auto_placement(&machine.id, on).await
    }

    /// Whether Demand powers the machine, as it does the cloud machines it created.
    pub async fn is_cloud(&self, id: &str) -> Result<bool> {
        self.can_wake(id).await
    }

    /// Whether the machine still exists: enrolled, or a cloud machine whose agent has not enrolled yet.
    pub async fn exists(&self, id: &str) -> Result<bool> {
        Ok(self.machines.get(id).await?.is_some() || self.can_wake(id).await?)
    }

    /// Starts a sleeping cloud machine again; a connected or own machine needs nothing.
    pub async fn rouse(&self, id: &str) -> Result<()> {
        if self.live.outbound(id).is_some() {
            return Ok(());
        }
        if let Some(waker) = self.waker.get() {
            waker.wake(id).await?;
        }
        Ok(())
    }

    /// Lets a machine sleep again if nothing runs on it or holds it.
    pub fn rest(&self, id: &str) {
        self.sleep_if_idle(id);
    }

    /// Waits until the machine's agent is connected, for at most `limit`.
    pub async fn wait_connected(&self, id: &str, limit: Duration) -> Result<()> {
        let waited = tokio::time::timeout(limit, async {
            while self.live.outbound(id).is_none() {
                tokio::time::sleep(POLL).await;
            }
        });
        waited.await.map_err(|_| {
            Error::bad_request(format!("The machine's agent did not connect within {} minutes.", limit.as_secs() / 60))
        })
    }
}
