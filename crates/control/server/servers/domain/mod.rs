//! Servers: game worlds created from an egg, with the owner's choices for its image, memory and variables.

mod address;

pub use address::{BridgeDirectory, PublicAddress};

use async_trait::async_trait;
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
    /// Published on the machine for TCP and UDP, and given to the game as `SERVER_PORT`.
    pub port: u16,
    /// Minutes without players before the server stops by itself; 0 never stops it.
    pub idle_after: u32,
    pub variables: Vec<ServerVariable>,
    pub state: ServerState,
    /// Unix seconds.
    pub created_at: i64,
    pub updated_at: i64,
}

/// Servers of one owner a list includes: all of them, or only `ids`.
#[derive(Clone, Debug)]
pub struct ServerFilter {
    pub owner_id: String,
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
    /// Name, image, memory, machine, port and idle stop.
    General,
    /// The egg variables.
    Variables,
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
    /// The server that has `port` on `machine_id`, if any.
    async fn port_user(&self, machine_id: &str, port: u16) -> Result<Option<String>>;
    /// How many servers are placed on the machine.
    async fn count_on(&self, machine_id: &str) -> Result<u64>;
}
