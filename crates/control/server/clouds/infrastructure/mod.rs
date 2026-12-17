//! Storage of the clouds module.

#[cfg(feature = "sql")]
mod sql;

use std::sync::Arc;

use crate::app::Services;
use crate::clouds::domain::{AccountRepository, BudgetRepository, CloudMachineRepository, UsageRepository};
use crate::db::Database;

#[cfg(feature = "sql")]
pub use sql::migrations;

pub struct Repositories {
    pub accounts: Arc<dyn AccountRepository>,
    pub machines: Arc<dyn CloudMachineRepository>,
    pub usage: Arc<dyn UsageRepository>,
    pub budgets: Arc<dyn BudgetRepository>,
}

pub fn repositories(services: &Services) -> Repositories {
    match &services.db {
        #[cfg(feature = "sql")]
        Database::Sql(db) => Repositories {
            accounts: Arc::new(sql::SqlAccounts::new(db.clone())),
            machines: Arc::new(sql::SqlCloudMachines::new(db.clone())),
            usage: Arc::new(sql::SqlUsage::new(db.clone())),
            budgets: Arc::new(sql::SqlBudgets::new(db.clone())),
        },
    }
}
