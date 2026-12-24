//! The rest of Demand, as notifications see it.

use async_trait::async_trait;
use voltrs::Result;

use crate::machines::domain::RunPhase;

/// What an event is about, resolved when it is told.
#[derive(Clone, Debug)]
pub struct Subject {
    pub owner_id: String,
    pub name: String,
}

/// The credits an owner entered for a cloud account.
#[derive(Clone, Debug)]
pub struct Credits {
    pub account_id: String,
    pub name: String,
    pub credits: f64,
    pub left: f64,
    /// When they were entered, and when they expire; Unix seconds.
    pub set_at: i64,
    pub expires_at: Option<i64>,
}

#[async_trait]
pub trait World: Send + Sync {
    async fn server(&self, id: &str) -> Result<Option<Subject>>;
    async fn machine(&self, id: &str) -> Result<Option<Subject>>;
    /// Whether Demand powers the machine in a cloud.
    async fn is_cloud(&self, machine_id: &str) -> Result<bool>;
    fn phase(&self, machine_id: &str, server_id: &str) -> Option<RunPhase>;
    async fn credits(&self, owner_id: &str) -> Result<Vec<Credits>>;
}
