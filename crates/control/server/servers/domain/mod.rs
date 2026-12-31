//! Servers: game worlds created from an egg, with the owner's choices for its image, memory and variables.

mod address;
mod home;
mod idle;
mod ports;

pub use address::{BridgeDirectory, PublicAddress};
pub use home::HomeBook;
pub use idle::IdlePolicy;
pub use ports::{MIN_PORT, PortSource, free_port, suggest as suggest_ports};

use async_trait::async_trait;
use demand_protocol::v1::{FilePatch, JavaAgent, Pack};
use voltrs::prelude::*;

/// Where a server is in its lifecycle (see `docs/domains/lifecycle.md`). Until machines and the agent
/// land, every server stays archived: its settings exist, no process does.
#[model]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum ServerState {
    Archived,
}

impl ServerState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Archived => "archived",
        }
    }

    pub fn parse(_value: &str) -> Self {
        Self::Archived
    }
}

/// The value the owner gave one egg variable, by its environment name.
#[model]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServerVariable {
    pub env: String,
    pub value: String,
}

/// A port the owner opened for something the game's settings do not name, such as a voice chat mod.
#[model]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwnPort {
    pub port: u16,
    /// What it is for, in the owner's words.
    pub name: String,
}

/// A server as stored. Pages get a `ServerView`, which leaves out variable values the owner may not see.
#[derive(Clone, Debug)]
pub struct Server {
    pub id: String,
    pub owner_id: String,
    pub name: String,
    pub egg_id: String,
    /// The egg's name when the server was created, so the list needs no catalogue lookup.
    pub egg_name: String,
    /// The runtime image reference chosen from the egg's images.
    pub image: String,
    /// The container's memory limit, and `SERVER_MEMORY`, in MiB.
    pub memory_mb: u32,
    /// The machine the server runs on; `None` until the owner picks one, or until the first start of a
    /// server placed automatically.
    pub machine_id: Option<String>,
    /// Demand creates the server's machine in the owner's cheapest cloud at the first start, and deletes
    /// it with the server.
    pub auto_placed: bool,
    /// Demand buys that machine as a spot machine: cheaper, and the cloud may take it back.
    pub auto_spot: bool,
    /// It runs only on such a machine, never on one of the owner's own.
    pub auto_cloud: bool,
    /// Published on the machine for TCP and UDP, and given to the game as `SERVER_PORT`.
    pub port: u16,
    /// Published beside `port` and those of the game, under the same number everywhere.
    pub own_ports: Vec<OwnPort>,
    /// Minutes without players before the server stops by itself; 0 never stops it.
    pub idle_after: u32,
    /// What an idle stop does to the machine; `None` takes the default, see `IdlePolicy::effective`.
    pub idle_policy: Option<IdlePolicy>,
    /// Set while a wake has placed the server on a new machine but not yet restored its backup there, so
    /// a wake cut short by a restart is redone instead of starting an empty world.
    pub restore_pending: bool,
    /// The owner accepted the Minecraft EULA for this server; eggs with the `eula` feature need it to start.
    pub eula_accepted: bool,
    /// Demand starts the server again after a crash, a few times; see `lifecycle::domain::next_restart`.
    pub auto_restart: bool,
    pub variables: Vec<ServerVariable>,
    pub state: ServerState,
    /// Unix seconds.
    pub created_at: i64,
    pub updated_at: i64,
}

/// Servers a list includes: those of one owner, or of everyone with `None`; all of them, or only `ids`.
#[derive(Clone, Debug)]
pub struct ServerFilter {
    pub owner_id: Option<String>,
    pub ids: Option<Vec<String>>,
}

/// One page of servers, newest first.
pub struct ServerPage {
    pub servers: Vec<Server>,
    pub total: u64,
}

/// Which settings an update writes, so saves of different tabs do not overwrite each other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsPart {
    /// Name, image, memory, machine, port, idle stop, idle policy and automatic restart.
    General,
    /// The egg variables.
    Variables,
    /// The ports its owner opened.
    Ports,
    /// The egg with its variables and image, as a modpack chooses them.
    Software,
}

/// What the servers module needs to know about modpacks, implemented by the packs module.
#[async_trait]
pub trait PackDirectory: Send + Sync {
    /// The pack the agent of `machine_id` installs before it starts `server`; `None` for a server without one.
    async fn pack_for(&self, server: &Server, machine_id: &str) -> Result<Option<Pack>>;
}

/// What the servers module needs to know about an egg it is not given, implemented by the games module.
#[async_trait]
pub trait GameDirectory: Send + Sync {
    /// Whether the egg brings an image that runs its x86 programs on ARM machines.
    async fn runs_on_arm(&self, egg_id: &str) -> Result<bool>;
    /// The disk a machine created for a server of the egg needs, in GB.
    async fn disk_gb(&self, egg_id: &str) -> Result<u32>;
}

/// What another module adds to the start of a server.
#[derive(Debug, Default)]
pub struct LaunchExtras {
    pub java_agent: Option<JavaAgent>,
    /// Patches applied after the egg's.
    pub files: Vec<FilePatch>,
}

/// What the servers module needs to know about the players' launcher, implemented by the launcher module.
#[async_trait]
pub trait LaunchDirectory: Send + Sync {
    /// Called right before `server` starts on its machine.
    async fn extras_for(&self, server: &Server) -> Result<LaunchExtras>;
}

#[async_trait]
pub trait ServerRepository: Send + Sync {
    async fn insert(&self, server: &Server) -> Result<()>;
    /// Writes one part of the settings and the egg name; a server deleted meanwhile is a 404, not re-created.
    async fn update(&self, server: &Server, part: SettingsPart) -> Result<()>;
    async fn get(&self, id: &str) -> Result<Option<Server>>;
    /// Servers matching any of `filters`; no filters match nothing.
    async fn list(&self, filters: &[ServerFilter], offset: u64, limit: u64) -> Result<ServerPage>;
    async fn delete(&self, id: &str) -> Result<()>;
    /// How many servers are placed on the machine.
    async fn count_on(&self, machine_id: &str) -> Result<u64>;
    /// The servers placed on the machine.
    async fn on_machine(&self, machine_id: &str) -> Result<Vec<Server>>;
    /// The servers a wake placed but has not restored yet.
    async fn restore_pending(&self) -> Result<Vec<Server>>;
}
