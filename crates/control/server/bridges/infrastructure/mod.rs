//! Storage of the bridges module.

#[cfg(feature = "sql")]
mod sql;

use std::sync::Arc;

use crate::app::Services;
use crate::bridges::domain::BridgeRepository;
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
