//! Personal API tokens: a script or an AI agent acts as the user who made the token.

use async_trait::async_trait;
use voltrs::Result;
use voltrs::prelude::*;

/// A token as its owner sees it. The secret is shown once at creation; only its SHA-256 is stored.
#[model]
#[derive(Clone, Debug)]
pub struct ApiToken {
    pub id: String,
    pub user_id: String,
    pub name: String,
    /// The last characters of the secret, to tell tokens apart.
    pub hint: String,
    /// Unix seconds.
    pub created_at: i64,
    /// Unix seconds; updated at most once a minute.
    pub last_used_at: Option<i64>,
}

#[async_trait]
pub trait ApiTokenRepository: Send + Sync {
    async fn create(&self, token: &ApiToken, hash: &str) -> Result<()>;
    async fn by_hash(&self, hash: &str) -> Result<Option<ApiToken>>;
    /// Newest first.
    async fn for_user(&self, user_id: &str) -> Result<Vec<ApiToken>>;
    async fn touch(&self, id: &str, at: i64) -> Result<()>;
    /// Removes the token if it belongs to `user_id`.
    async fn delete(&self, user_id: &str, id: &str) -> Result<()>;
    async fn delete_for_user(&self, user_id: &str) -> Result<()>;
}
