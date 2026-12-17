//! Storage of the servers module.

#[cfg(feature = "sql")]
mod sql;

use std::sync::Arc;

use crate::app::Services;
use crate::db::Database;
use crate::servers::domain::ServerRepository;

#[cfg(feature = "sql")]
pub use sql::migrations;

/// The server repository for the configured database.
pub fn servers(services: &Services) -> Arc<dyn ServerRepository> {
    match &services.db {
        #[cfg(feature = "sql")]
        Database::Sql(db) => Arc::new(sql::SqlServers::new(db.clone())),
    }
}
