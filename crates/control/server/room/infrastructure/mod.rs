//! Storage of the room module.

#[cfg(feature = "sql")]
mod sql;

use std::sync::Arc;

use crate::app::Services;
use crate::db::Database;
use crate::room::domain::LimitRepository;

#[cfg(feature = "sql")]
pub use sql::migrations;

/// The limit repository for the configured database.
pub fn limits(services: &Services) -> Arc<dyn LimitRepository> {
    match &services.db {
        #[cfg(feature = "sql")]
        Database::Sql(db) => Arc::new(sql::SqlLimits::new(db.clone())),
    }
}
