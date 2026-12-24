//! Storage of the storage module.

#[cfg(feature = "sql")]
mod sql;
mod ticker;

use std::sync::Arc;

use crate::app::Services;
use crate::db::Database;
use crate::storage::application::Stores;

#[cfg(feature = "sql")]
pub use sql::migrations;
pub use ticker::run;

pub fn repositories(services: &Services) -> Stores {
    match &services.db {
        #[cfg(feature = "sql")]
        Database::Sql(db) => Stores {
            targets: Arc::new(sql::SqlTargets::new(db.clone())),
            policies: Arc::new(sql::SqlPolicies::new(db.clone())),
            usage: Arc::new(sql::SqlUsage::new(db.clone())),
            checks: Arc::new(sql::SqlChecks::new(db.clone())),
        },
    }
}
