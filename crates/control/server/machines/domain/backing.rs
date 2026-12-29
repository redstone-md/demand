//! What stands behind machines Demand creates and powers itself, as a cloud account does.

use async_trait::async_trait;
use voltrs::Result;

/// The metadata service that announces a spot machine's interruption, by cloud.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InterruptionNotice {
    Aws,
    Gcp,
}

/// A machine its cloud may take back.
#[derive(Clone, Copy, Debug)]
pub struct SpotMachine {
    pub notice: InterruptionNotice,
    /// When the cloud announced its last interruption, Unix seconds; `None` since it was started again.
    pub interrupted_at: Option<i64>,
}

/// Powers machines that sleep between sessions, such as cloud instances. Machines it does not know,
/// such as a home server, are left alone.
#[async_trait]
pub trait Waker: Send + Sync {
    /// Whether Demand can start this machine when it is offline.
    async fn can_wake(&self, machine_id: &str) -> Result<bool>;
    /// Starts the machine; false when Demand cannot.
    async fn wake(&self, machine_id: &str) -> Result<bool>;
    /// Stops the machine once nothing runs on it.
    async fn sleep(&self, machine_id: &str) -> Result<()>;
    /// Deletes what backed a machine that was removed.
    async fn removed(&self, machine_id: &str) -> Result<()>;
    /// The machine as a spot machine; `None` for any other, whose agent has nothing to watch for.
    async fn spot(&self, machine_id: &str) -> Result<Option<SpotMachine>>;
    /// The cloud announced at `at`, Unix seconds, that it takes the machine back.
    async fn interrupted(&self, machine_id: &str, at: i64) -> Result<()>;
    /// The cloud started a machine it had taken back, without being asked: it bills again.
    async fn returned(&self, machine_id: &str) -> Result<()>;
}

/// The disk of a machine created for a server: Ubuntu, Podman, a Java image and a large world.
pub const AUTO_DISK_GB: u32 = 16;
/// The same for a game Steam installs, which alone takes 10 GB and more.
pub const STEAM_DISK_GB: u32 = 40;

/// The machine a server placed automatically needs.
#[derive(Clone, Debug)]
pub struct MachineOrder {
    pub name: String,
    /// The server's memory; the machine has more, for the system.
    pub memory_mb: u32,
    pub disk_gb: u32,
    /// Bought as a spot machine.
    pub spot: bool,
}

/// Creates machines for servers placed automatically, such as the cheapest instance in the owner's clouds.
#[async_trait]
pub trait Provisioner: Send + Sync {
    /// Whether the owner has somewhere to create a machine.
    async fn can_provision(&self, owner_id: &str) -> Result<bool>;
    /// Creates a machine that fits the order and returns its id.
    async fn provision(&self, owner_id: &str, order: MachineOrder) -> Result<String>;
    /// Deletes a machine created for a server that is gone.
    async fn release(&self, machine_id: &str) -> Result<()>;
}
