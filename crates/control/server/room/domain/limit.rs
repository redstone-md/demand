//! An optional limit: at most so many of these servers at once, wherever they run.

use async_trait::async_trait;
use voltrs::Result;

/// A limit as stored.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Limit {
    pub id: String,
    pub owner_id: String,
    pub name: String,
    /// How many of its servers run at a time; at least 1.
    pub max_running: u32,
    /// Whether a member's start may put an empty server of the limit to sleep that the member has no power over.
    pub open_swap: bool,
    /// Unix seconds.
    pub created_at: i64,
    pub updated_at: i64,
}

#[async_trait]
pub trait LimitRepository: Send + Sync {
    /// Stores the limit and makes `servers` its only servers; a server of another limit is a conflict.
    async fn save(&self, limit: &Limit, servers: &[String]) -> Result<()>;
    async fn get(&self, id: &str) -> Result<Option<Limit>>;
    /// The limits of these owners, by name.
    async fn owned_by(&self, owners: &[String]) -> Result<Vec<Limit>>;
    /// The limit server `server_id` is under.
    async fn of_server(&self, server_id: &str) -> Result<Option<Limit>>;
    /// The ids of the limit's servers.
    async fn servers(&self, id: &str) -> Result<Vec<String>>;
    /// Deletes the limit; its servers stay, under none.
    async fn delete(&self, id: &str) -> Result<()>;
    /// Takes a deleted server out of its limit.
    async fn forget_server(&self, server_id: &str) -> Result<()>;
}
