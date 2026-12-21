//! Libraries: servers of one owner that share a number of running places, and who gives a place up when
//! another server starts.

mod admission;
mod refusal;
mod swap;

pub use admission::{Capacity, Decision, Holding, Member, Occupant, decide, occupied};
pub use refusal::{Holder, Reason, Refusal};
pub use swap::{Swap, SwapStage};

use async_trait::async_trait;
use voltrs::Result;

/// A library as stored.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Library {
    pub id: String,
    pub owner_id: String,
    pub name: String,
    /// How many of its servers run at a time; at least 1.
    pub max_running: u32,
    /// The machine all its servers are on, whose memory they share; `None` when they may be anywhere.
    pub machine_id: Option<String>,
    /// Whether a member's start may stop an idle server the member has no power over.
    pub open_swap: bool,
    /// Unix seconds.
    pub created_at: i64,
    pub updated_at: i64,
}

#[async_trait]
pub trait LibraryRepository: Send + Sync {
    /// Stores the library and makes `servers` its only servers; a server of another library is a conflict.
    async fn save(&self, library: &Library, servers: &[String]) -> Result<()>;
    async fn get(&self, id: &str) -> Result<Option<Library>>;
    /// The libraries of these owners, by name.
    async fn owned_by(&self, owners: &[String]) -> Result<Vec<Library>>;
    /// The library server `server_id` is in.
    async fn of_server(&self, server_id: &str) -> Result<Option<Library>>;
    /// The ids of the library's servers.
    async fn servers(&self, id: &str) -> Result<Vec<String>>;
    /// Deletes the library; its servers stay, in no library.
    async fn delete(&self, id: &str) -> Result<()>;
    /// Takes a deleted server out of its library.
    async fn forget_server(&self, server_id: &str) -> Result<()>;
}
