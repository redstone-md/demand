//! Machines something else backs, such as a cloud account: creating, waking and deleting them through it.

use std::sync::Arc;

use voltrs::{Error, Result};

use super::MachineService;
use crate::machines::domain::{Provisioner, Waker};

const NO_CLOUD: &str = "Connect a cloud account to place servers automatically.";

impl MachineService {
    /// Lets machines be started and stopped by whoever backs them, such as a cloud account.
    pub fn set_waker(&self, waker: Arc<dyn Waker>) {
        let _ = self.waker.set(waker);
    }

    /// Lets servers placed automatically get a machine created for them.
    pub fn set_provisioner(&self, provisioner: Arc<dyn Provisioner>) {
        let _ = self.provisioner.set(provisioner);
    }

    /// Whether the owner has a cloud to create machines in.
    pub async fn can_provision(&self, owner_id: &str) -> Result<bool> {
        match self.provisioner.get() {
            Some(provisioner) => provisioner.can_provision(owner_id).await,
            None => Ok(false),
        }
    }

    /// Creates a machine for a server of `memory_mb`, in the cheapest place that fits it, as a
    /// spot machine if asked.
    pub async fn provision(&self, owner_id: &str, name: &str, memory_mb: u32, spot: bool) -> Result<String> {
        let provisioner = self.provisioner.get().ok_or_else(|| Error::bad_request(NO_CLOUD))?;
        provisioner.provision(owner_id, name, memory_mb, spot).await
    }

    /// Deletes a machine created for a server. Without clouds it fails, so the server is kept and its
    /// paid machine is not forgotten.
    pub async fn release(&self, id: &str) -> Result<()> {
        self.not_held(id)?;
        let provisioner = self.provisioner.get().ok_or_else(|| Error::internal("cloud machines are unavailable"))?;
        provisioner.release(id).await
    }

    /// Whether Demand can start this offline machine.
    pub async fn can_wake(&self, id: &str) -> Result<bool> {
        match self.waker.get() {
            Some(waker) => waker.can_wake(id).await,
            None => Ok(false),
        }
    }
}
