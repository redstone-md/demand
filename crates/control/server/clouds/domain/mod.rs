//! Cloud accounts an owner connects, and the machines Demand created in them.

mod spend;

use async_trait::async_trait;

pub use spend::{Budget, BudgetRepository, Usage, UsageKind, UsageRepository};
use voltrs::prelude::*;

/// A cloud Demand can create machines in.
#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum CloudProvider {
    Aws,
}

impl CloudProvider {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Aws => "aws",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        (value == "aws").then_some(Self::Aws)
    }
}

/// An owner's keys for one cloud and region. The secret is stored sealed, never in the clear.
#[derive(Clone, Debug)]
pub struct CloudAccount {
    pub id: String,
    pub owner_id: String,
    pub provider: CloudProvider,
    pub name: String,
    pub region: String,
    /// The public half of the key, such as an AWS access key id; shown to tell keys apart.
    pub key_id: String,
    pub sealed_secret: String,
    pub created_at: i64,
}

/// A machine Demand created in a cloud account. Its id is the machine's, known before the agent enrols.
#[derive(Clone, Debug)]
pub struct CloudMachine {
    pub machine_id: String,
    pub owner_id: String,
    pub account_id: String,
    /// The machine's name, kept for the time before its agent enrols.
    pub name: String,
    /// The cloud's id, such as `i-0abc…`.
    pub instance_id: String,
    pub machine_type: String,
    pub disk_gb: u32,
    pub created_at: i64,
}

#[async_trait]
pub trait AccountRepository: Send + Sync {
    async fn insert(&self, account: &CloudAccount) -> Result<()>;
    async fn get(&self, id: &str) -> Result<Option<CloudAccount>>;
    /// An owner's accounts, by name.
    async fn list(&self, owner_id: &str) -> Result<Vec<CloudAccount>>;
    async fn delete(&self, id: &str) -> Result<()>;
}

#[async_trait]
pub trait CloudMachineRepository: Send + Sync {
    async fn insert(&self, machine: &CloudMachine) -> Result<()>;
    async fn get(&self, machine_id: &str) -> Result<Option<CloudMachine>>;
    /// An owner's cloud machines, newest first.
    async fn list(&self, owner_id: &str) -> Result<Vec<CloudMachine>>;
    async fn count_in(&self, account_id: &str) -> Result<u64>;
    async fn delete(&self, machine_id: &str) -> Result<()>;
}
