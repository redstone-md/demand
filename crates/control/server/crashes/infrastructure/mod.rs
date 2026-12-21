//! Storage of the crashes module.

#[cfg(feature = "sql")]
mod sql;

use std::sync::Arc;

use crate::app::Services;
use crate::crashes::domain::CrashRepository;
use crate::db::Database;

#[cfg(feature = "sql")]
pub use sql::migrations;

pub fn crashes(services: &Services) -> Arc<dyn CrashRepository> {
    match &services.db {
        #[cfg(feature = "sql")]
        Database::Sql(db) => Arc::new(sql::SqlCrashes::new(db.clone())),
    }
}
