//! Storage of the storage module.

#[cfg(feature = "sql")]
mod sql;

use std::sync::Arc;

use crate::app::Services;
use crate::db::Database;
use crate::storage::application::Stores;

#[cfg(feature = "sql")]
pub use sql::migrations;

pub fn repositories(services: &Services) -> Stores {
    match &services.db {
        #[cfg(feature = "sql")]
        Database::Sql(db) => Stores {
            targets: Arc::new(sql::SqlTargets::new(db.clone())),
            policies: Arc::new(sql::SqlPolicies::new(db.clone())),
            usage: Arc::new(sql::SqlUsage::new(db.clone())),
        },
    }
}
