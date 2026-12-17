//! Cloud adapters: each cloud implements [`ComputeProvider`], and the control plane drives machines through it
//! without knowing which cloud is behind them.

pub mod aws;

use async_trait::async_trait;

/// Why a cloud call failed, in terms the console can show to the owner.
#[derive(Debug, thiserror::Error)]
pub enum ProviderError {
    /// The keys are wrong, or the role behind them lacks a permission.
    #[error("the cloud refused the keys: {0}")]
    Denied(String),
    /// The machine no longer exists in the cloud.
    #[error("the machine no longer exists in the cloud")]
    Gone,
    /// Asked for something the cloud does not offer, such as an unknown machine type.
    #[error("{0}")]
    Unsupported(String),
    /// Any other failure the cloud reported.
    #[error("the cloud reported an error: {0}")]
    Api(String),
}

pub type Result<T> = std::result::Result<T, ProviderError>;

/// A processor family; images and machine types are per architecture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arch {
    Amd64,
    Arm64,
}

/// A machine type the owner can pick.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offer {
    pub name: &'static str,
    pub cpus: u32,
    pub memory_mb: u32,
    pub arch: Arch,
}

/// An estimated price in US dollars.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Price {
    /// Per hour while the machine runs, its address included.
    pub running_per_hour: f64,
    /// Per GB of disk and month, billed while the machine runs and while it sleeps.
    pub disk_gb_per_month: f64,
}

impl Price {
    /// What `disk_gb` of disk costs per hour, running or not.
    pub fn disk_per_hour(&self, disk_gb: u32) -> f64 {
        self.disk_gb_per_month * f64::from(disk_gb) / HOURS_PER_MONTH
    }
}

/// The month cloud price lists use.
pub const HOURS_PER_MONTH: f64 = 730.0;

/// What to create.
#[derive(Clone, Debug)]
pub struct VmSpec {
    /// Shown in the cloud's console, so the owner recognises the machine there.
    pub name: String,
    pub machine_type: String,
    pub disk_gb: u32,
    /// A shell script run once at first boot: it installs and enrols the agent.
    pub user_data: String,
    /// Tags the cloud resource with the Demand machine id.
    pub machine_id: String,
    /// An image to boot instead of the adapter's default Ubuntu LTS; for tests and private images.
    pub image: Option<String>,
}

/// The cloud's id of a machine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VmHandle(pub String);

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

/// One cloud account, with its keys and region.
#[async_trait]
pub trait ComputeProvider: Send + Sync {
    /// Checks the keys and the region with a read-only call.
    async fn verify(&self) -> Result<()>;
    /// Machine types offered for game servers.
    fn offers(&self) -> &'static [Offer];
    async fn create(&self, spec: &VmSpec) -> Result<VmHandle>;
    async fn start(&self, vm: &VmHandle) -> Result<()>;
    async fn stop(&self, vm: &VmHandle) -> Result<()>;
    async fn delete(&self, vm: &VmHandle) -> Result<()>;
    async fn status(&self, vm: &VmHandle) -> Result<VmStatus>;
}
