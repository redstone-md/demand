//! Cloud adapters: each cloud implements [`ComputeProvider`], and the control plane drives machines through it
//! without knowing which cloud is behind them.

pub mod aws;
mod catalog;
mod error;
pub mod gcp;

use async_trait::async_trait;

pub use catalog::{Arch, Catalog, HOURS_PER_MONTH, Offer, Price, SpotRate};
pub use error::{ProviderError, Result};

/// How a machine is bought.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Market {
    #[default]
    OnDemand,
    /// Spare capacity: cheaper, and the cloud may stop the machine at two minutes' notice or less.
    Spot,
}

/// What to create.
#[derive(Clone, Debug)]
pub struct VmSpec {
    /// Shown in the cloud's console, so the owner recognises the machine there.
    pub name: String,
    pub machine_type: String,
    pub disk_gb: u32,
    pub market: Market,
    /// A shell script run once at first boot: it installs and enrols the agent.
    pub user_data: String,
    /// Tags the cloud resource with the Demand machine id.
    pub machine_id: String,
    /// An image to boot instead of the adapter's default Ubuntu LTS; for tests and private images.
    pub image: Option<String>,
}

/// A machine in the cloud, with what an adapter needs to act on it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VmHandle {
    /// The cloud's id, as `create` returned it.
    pub id: String,
    /// The Demand machine id the cloud's resources are tagged with.
    pub machine_id: String,
    pub market: Market,
}

/// A machine just created.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Created {
    pub id: String,
    /// The zone it landed in, whose spot price it pays; `None` when the cloud did not say.
    pub zone: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VmState {
    Pending,
    Running,
    Stopping,
    Stopped,
    /// Deleted, or being deleted.
    Gone,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VmStatus {
    pub state: VmState,
    pub public_ip: Option<String>,
}

/// One cloud account, with its keys and region. A new cloud implements this trait and a [`Catalog`].
#[async_trait]
pub trait ComputeProvider: Send + Sync {
    /// Checks the keys and the region with a read-only call.
    async fn verify(&self) -> Result<()>;
    /// What the cloud offers, known without keys.
    fn catalog(&self) -> &'static Catalog;
    /// What spot machines of the offered types cost now in this account's region, per zone where zones differ.
    async fn spot_rates(&self) -> Result<Vec<SpotRate>>;
    /// Creates a running machine. On an error nothing is left behind that could bill.
    async fn create(&self, spec: &VmSpec) -> Result<Created>;
    async fn start(&self, vm: &VmHandle) -> Result<()>;
    async fn stop(&self, vm: &VmHandle) -> Result<()>;
    /// Deletes the machine, its disk and whatever could launch it again; one already gone is not an error.
    async fn delete(&self, vm: &VmHandle) -> Result<()>;
    async fn status(&self, vm: &VmHandle) -> Result<VmStatus>;
    /// Deletes what the adapter made for all machines of the account, once the owner removes it.
    async fn forget(&self) -> Result<()> {
        Ok(())
    }
}
