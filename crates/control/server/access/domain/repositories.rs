use async_trait::async_trait;
use voltrs::Result;

use super::{Grant, Invite, Rights};

/// Grants; there is at most one per grantor and grantee.
#[async_trait]
pub trait GrantRepository: Send + Sync {
    /// Stores a new grant; a conflict when the same accounts already have one, which only an edit changes.
    async fn insert(&self, grant: &Grant) -> Result<()>;
    async fn get(&self, id: &str) -> Result<Option<Grant>>;
    async fn for_grantee(&self, grantee_id: &str) -> Result<Vec<Grant>>;
    /// Every grant, to follow invite chains; teams are small.
    async fn all(&self) -> Result<Vec<Grant>>;
    async fn set_rights(&self, id: &str, rights: &Rights, at: i64) -> Result<()>;
    async fn touch(&self, ids: &[String], at: i64) -> Result<()>;
    async fn delete(&self, id: &str) -> Result<()>;
    /// Removes every grant the user gives or holds, when the account goes.
    async fn delete_for_user(&self, user_id: &str) -> Result<()>;
}

/// Pending invitations.
#[async_trait]
pub trait InviteRepository: Send + Sync {
    async fn insert(&self, invite: &Invite) -> Result<()>;
    async fn get(&self, id: &str) -> Result<Option<Invite>>;
    async fn by_token(&self, token_hash: &str) -> Result<Option<Invite>>;
    async fn for_grantor(&self, grantor_id: &str) -> Result<Vec<Invite>>;
    /// Gives the invite a new link; the old one stops working.
    async fn rotate(&self, id: &str, token_hash: &str, expires_at: i64) -> Result<()>;
    /// Deletes the invite with this token and returns it, if this call deleted it: a link works once even
    /// when two people open it at the same time.
    async fn take(&self, token_hash: &str) -> Result<Option<Invite>>;
    async fn delete(&self, id: &str) -> Result<()>;
    async fn delete_for_user(&self, user_id: &str) -> Result<()>;
}
