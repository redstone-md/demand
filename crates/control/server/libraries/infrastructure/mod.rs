//! Storage of the libraries module.

#[cfg(feature = "sql")]
mod sql;

use std::sync::Arc;

use crate::app::Services;
use crate::db::Database;
use crate::libraries::domain::LibraryRepository;

#[cfg(feature = "sql")]
pub use sql::migrations;

/// The library repository for the configured database.
pub fn libraries(services: &Services) -> Arc<dyn LibraryRepository> {
    match &services.db {
        #[cfg(feature = "sql")]
        Database::Sql(db) => Arc::new(sql::SqlLibraries::new(db.clone())),
    }
}
