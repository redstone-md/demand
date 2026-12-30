//! Machines: computers that run games through `demand-agent`, and the one-time tokens that enrol them.

mod backing;
mod capacity;
mod console;
mod history;
mod usage;

use async_trait::async_trait;
use voltrs::prelude::*;

pub use backing::{AUTO_DISK_GB, InterruptionNotice, MachineOrder, Provisioner, STEAM_DISK_GB, SpotMachine, Waker};
pub use capacity::{Load, OwnMachine, best, stays, system_mb, usable_mb};
pub use console::{ConsoleEvent, ConsoleLine};
pub use history::{HistoryPoint, Sample, SampleRepository, Tier};
pub use usage::{ServerUsage, UsagePoint};

/// The container runtime an agent reported.
#[model]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "lowercase")]
pub enum MachineRuntime {
    /// The agent has not connected yet, or did not say.
    #[default]
    Unknown,
    Docker,
    Podman,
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
    /// The agent can watch for a spot machine being taken back; false from an older one.
    pub watches_preemption: bool,
    /// The panel runs on this machine too.
    pub beside_panel: bool,
}

impl MachineFacts {
    /// Memory in MiB; 0 before the first connection.
    pub fn memory_mb(&self) -> u32 {
        u32::try_from(self.memory_bytes / (1024 * 1024)).unwrap_or(u32::MAX)
    }

    /// Whether servers can run there: they are containers, and the agent starts those through Docker or Podman.
    pub fn hosts(&self) -> bool {
        matches!(self.runtime, MachineRuntime::Docker | MachineRuntime::Podman)
    }

    /// Whether the processor is an ARM one; an unknown one counts as x86.
    pub fn arm(&self) -> bool {
        !matches!(self.arch.as_str(), "" | "x86_64")
    }

    /// Whether a game in `image` runs on this processor. Java games run on any; the others download programs
    /// built for x86, whatever their image was built for, and need the emulator of a box64 image on ARM.
    pub fn runs(&self, image: &str) -> bool {
        image.contains("java") || self.arm() == image.ends_with(":box64")
    }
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
    /// Running or on its way up or down, so there is nothing to start.
    pub fn is_up(&self) -> bool {
        !matches!(self.phase, RunPhase::Offline | RunPhase::Failed)
    }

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
    /// Gives every machine of owner `from` to owner `to`.
    async fn hand_over(&self, from: &str, to: &str) -> Result<()>;
    async fn delete(&self, id: &str) -> Result<()>;
}

#[async_trait]
pub trait TokenRepository: Send + Sync {
    async fn insert(&self, token: &EnrolmentToken) -> Result<()>;
    /// Unexpired tokens of an owner, newest first.
    async fn pending(&self, owner_id: &str, now: i64) -> Result<Vec<EnrolmentToken>>;
    async fn get(&self, id: &str) -> Result<Option<EnrolmentToken>>;
    /// Removes and returns the unexpired token with this secret hash, so it works once even under races.
    async fn take(&self, secret_sha256: &str, now: i64) -> Result<Option<EnrolmentToken>>;
    /// Gives every token of owner `from` to owner `to`.
    async fn hand_over(&self, from: &str, to: &str) -> Result<()>;
    async fn delete(&self, id: &str) -> Result<()>;
}

#[async_trait]
pub trait AuthorityRepository: Send + Sync {
    async fn load(&self) -> Result<Option<StoredAuthority>>;
    /// Stores the authority unless one exists; returns the one that is stored afterwards.
    async fn init(&self, authority: &StoredAuthority) -> Result<StoredAuthority>;
}

#[cfg(test)]
mod tests {
    use super::{MachineFacts, MachineRuntime};

    #[test]
    fn only_container_machines_with_a_fitting_processor_are_offered() {
        let machine = |runtime, arch: &str| MachineFacts { runtime, arch: arch.into(), ..MachineFacts::default() };
        let (pc, board) = (machine(MachineRuntime::Docker, "x86_64"), machine(MachineRuntime::Podman, "aarch64"));
        assert!(pc.hosts() && pc.runs("ghcr.io/games:source"));
        assert!(board.hosts() && board.runs("ghcr.io/yolks:java_21") && !board.runs("ghcr.io/games:source"));
        assert!(board.runs("ghcr.io/yolks:box64") && !pc.runs("ghcr.io/yolks:box64"));
        assert!(!machine(MachineRuntime::default(), "x86_64").hosts());
    }
}
