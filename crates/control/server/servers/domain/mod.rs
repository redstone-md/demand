//! Servers: game worlds created from an egg, with the owner's choices for its image, memory and variables.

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

#[model]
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
    pub variables: Vec<ServerVariable>,
    pub state: ServerState,
    /// Unix seconds.
    pub created_at: i64,
    pub updated_at: i64,
}

/// One page of an owner's servers, newest first.
pub struct ServerPage {
    pub servers: Vec<Server>,
    pub total: u64,
}

#[async_trait]
pub trait ServerRepository: Send + Sync {
    /// Inserts the server, or replaces the one with the same id.
    async fn save(&self, server: &Server) -> Result<()>;
    async fn get(&self, id: &str) -> Result<Option<Server>>;
    async fn list(&self, owner_id: &str, offset: u64, limit: u64) -> Result<ServerPage>;
    async fn delete(&self, id: &str) -> Result<()>;
}
