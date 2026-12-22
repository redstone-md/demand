//! Storage of the bridges module.

#[cfg(feature = "sql")]
mod sql;

use std::sync::Arc;

use crate::app::Services;
use crate::bridges::domain::{BridgeRepository, EntranceRepository};
use crate::db::Database;

#[cfg(feature = "sql")]
pub use sql::migrations;

/// The bridge repository for the configured database.
pub fn bridges(services: &Services) -> Arc<dyn BridgeRepository> {
    match &services.db {
        #[cfg(feature = "sql")]
        Database::Sql(db) => Arc::new(sql::SqlBridges::new(db.clone())),
    }
}

/// The entrance repository for the configured database.
pub fn entrances(services: &Services) -> Arc<dyn EntranceRepository> {
    match &services.db {
        #[cfg(feature = "sql")]
        Database::Sql(db) => Arc::new(sql::SqlBridges::new(db.clone())),
    }
}
