//! Machines: computers that run games through `demand-agent`, and the one-time tokens that enrol them.

mod capacity;
mod console;
mod history;

use async_trait::async_trait;
use voltrs::prelude::*;

use crate::auth::domain::User;

pub use capacity::{OwnMachine, least_loaded};
pub use console::{ConsoleEvent, ConsoleLine};
pub use history::{HistoryPoint, Sample, SampleRepository, Tier};

/// The container runtime an agent reported.
#[model]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "lowercase")]
pub enum MachineRuntime {
    /// The agent has not connected yet, or did not say.
    #[default]
    Unknown,
    Docker,
    Builtin,
}

/// What the agent reports when it connects; empty until the first connection.
#[model]
#[derive(Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct MachineFacts {
    pub hostname: String,
    pub os: String,
    /// The os-release id, such as `ubuntu`; empty on systems without one.
    pub distribution: String,
    pub kernel: String,
    pub arch: String,
    pub cpus: u32,
    pub memory_bytes: u64,
    pub disk_bytes: u64,
    pub runtime: MachineRuntime,
    pub agent_version: String,
    /// Unix seconds; 0 when unknown.
    pub boot_time: i64,
}

/// Every process of one program on a machine, summed.
#[model]
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ProcessUsage {
    pub name: String,
    /// Share of all CPUs, 0 to 1.
    pub cpu: f32,
    pub memory_bytes: u64,
    pub count: u32,
}

/// What a bridge machine's links to game machines carry, from its last heartbeat.
#[model]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BridgeTraffic {
    /// Links from game machines that are up.
    pub links: u32,
    /// Player connections and UDP flows open over them.
    pub streams: u32,
    /// Since the agent started.
    pub bytes_sent: u64,
    pub bytes_received: u64,
}

/// Where a server is on its machine, as the agent last reported it.
#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum RunPhase {
    Offline,
    /// The start waits for its machine, which is being started in its cloud.
    Waking,
    Installing,
    Starting,
    Online,
    Stopping,
    Failed,
}

/// A server's phase on its machine, with why it failed or what it last printed.
#[model]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServerRun {
    pub phase: RunPhase,
    pub detail: String,
}

impl ServerRun {
    /// A server its connected machine never reported: not running.
    pub fn offline() -> Self {
        Self { phase: RunPhase::Offline, detail: String::new() }
    }
}

/// Who plays on an online server, as its agent last counted.
#[model]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Players {
    pub online: u32,
    /// The game's player limit, when it reports one.
    pub max: Option<u32>,
    /// Names the game listed; Minecraft lists at most 12, so there can be fewer than `online`.
    pub names: Vec<String>,
    /// Unix milliseconds when the count arrived.
    pub at: i64,
}

/// An enrolled machine as stored.
#[derive(Clone, Debug)]
pub struct Machine {
    pub id: String,
    pub owner_id: String,
    pub name: String,
    /// SHA-256 of the client certificate issued at enrolment, hex; the gateway finds the machine by it.
    pub certificate_sha256: String,
    pub facts: MachineFacts,
    /// Unix seconds.
    pub enrolled_at: i64,
    /// The last connect or disconnect; `None` before the first connection.
    pub last_seen_at: Option<i64>,
    /// The owner lets automatic placement put servers here; never on cloud machines Demand creates.
    pub auto_placement: bool,
}

/// A token that enrols one machine. Only the hash of its secret is stored.
#[derive(Clone, Debug)]
pub struct EnrolmentToken {
    pub id: String,
    pub owner_id: String,
    /// The name the machine gets.
    pub name: String,
    pub secret_sha256: String,
    pub created_at: i64,
    pub expires_at: i64,
}

/// The gateway's certificate authority, PEM.
#[derive(Clone, Debug)]
pub struct StoredAuthority {
    pub certificate_pem: String,
    pub key_pem: String,
}

#[async_trait]
pub trait MachineRepository: Send + Sync {
    async fn insert(&self, machine: &Machine) -> Result<()>;
    async fn get(&self, id: &str) -> Result<Option<Machine>>;
    async fn by_certificate(&self, sha256: &str) -> Result<Option<Machine>>;
    async fn list(&self, owner_id: &str) -> Result<Vec<Machine>>;
    /// Stores what the agent reported and when; a removed machine stays removed.
    async fn seen(&self, id: &str, facts: Option<&MachineFacts>, at: i64) -> Result<()>;
    async fn set_auto_placement(&self, id: &str, on: bool) -> Result<()>;
    async fn delete(&self, id: &str) -> Result<()>;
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
}

/// Creates machines for servers placed automatically, such as the cheapest instance in the owner's clouds.
#[async_trait]
pub trait Provisioner: Send + Sync {
    /// Whether the owner has somewhere to create a machine.
    async fn can_provision(&self, owner_id: &str) -> Result<bool>;
    /// Creates a machine that fits a server of `memory_mb` and returns its id.
    async fn provision(&self, owner: &User, name: &str, memory_mb: u32) -> Result<String>;
    /// Deletes a machine created for a server that is gone.
    async fn release(&self, owner: &User, machine_id: &str) -> Result<()>;
}

#[async_trait]
pub trait TokenRepository: Send + Sync {
    async fn insert(&self, token: &EnrolmentToken) -> Result<()>;
    /// Unexpired tokens of an owner, newest first.
    async fn pending(&self, owner_id: &str, now: i64) -> Result<Vec<EnrolmentToken>>;
    async fn get(&self, id: &str) -> Result<Option<EnrolmentToken>>;
    /// Removes and returns the unexpired token with this secret hash, so it works once even under races.
    async fn take(&self, secret_sha256: &str, now: i64) -> Result<Option<EnrolmentToken>>;
    async fn delete(&self, id: &str) -> Result<()>;
}

#[async_trait]
pub trait AuthorityRepository: Send + Sync {
    async fn load(&self) -> Result<Option<StoredAuthority>>;
    /// Stores the authority unless one exists; returns the one that is stored afterwards.
    async fn init(&self, authority: &StoredAuthority) -> Result<StoredAuthority>;
}
