//! Storage of the moves module.

#[cfg(feature = "sql")]
mod sql;
mod ticker;

use std::sync::Arc;

use crate::app::Services;
use crate::db::Database;
use crate::moves::domain::HomeRepository;

#[cfg(feature = "sql")]
pub use sql::migrations;
pub use ticker::run;

/// The home repository for the configured database.
pub fn homes(services: &Services) -> Arc<dyn HomeRepository> {
    match &services.db {
        #[cfg(feature = "sql")]
        Database::Sql(db) => Arc::new(sql::SqlHomes::new(db.clone())),
    }
}
