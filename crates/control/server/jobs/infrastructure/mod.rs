//! Storage of the jobs module.

#[cfg(feature = "sql")]
mod sql;

use std::sync::Arc;

use crate::app::Services;
use crate::db::Database;
use crate::jobs::domain::JobRepository;

#[cfg(feature = "sql")]
pub use sql::migrations;

/// The job repository for the configured database.
pub fn jobs(services: &Services) -> Arc<dyn JobRepository> {
    match &services.db {
        #[cfg(feature = "sql")]
        Database::Sql(db) => Arc::new(sql::SqlJobs::new(db.clone())),
    }
}
