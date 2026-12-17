//! Storage of the clouds module.

#[cfg(feature = "sql")]
mod sql;

use std::sync::Arc;

use crate::app::Services;
use crate::clouds::domain::{AccountRepository, CloudMachineRepository};
use crate::db::Database;

#[cfg(feature = "sql")]
pub use sql::migrations;

pub struct Repositories {
    pub accounts: Arc<dyn AccountRepository>,
    pub machines: Arc<dyn CloudMachineRepository>,
}

pub fn repositories(services: &Services) -> Repositories {
    match &services.db {
        #[cfg(feature = "sql")]
        Database::Sql(db) => Repositories {
            accounts: Arc::new(sql::SqlAccounts::new(db.clone())),
            machines: Arc::new(sql::SqlCloudMachines::new(db.clone())),
        },
    }
}
