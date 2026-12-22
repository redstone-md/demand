//! Which of a server's homes is the current one.

use async_trait::async_trait;
use voltrs::Result;

/// What the servers module needs to know about moves, implemented by the moves module.
#[async_trait]
pub trait HomeBook: Send + Sync {
    /// How often the server's home has changed. A start carries it, so an agent the server left while it was away
    /// does not start it again.
    async fn epoch(&self, server_id: &str) -> Result<u64>;
}
