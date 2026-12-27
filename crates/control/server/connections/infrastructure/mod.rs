//! Storage of connected apps.

#[cfg(feature = "sql")]
mod sql;

use std::sync::Arc;

use super::domain::ConnectionRepository;
use crate::db::Database;

#[cfg(feature = "sql")]
pub use sql::migrations;

pub fn repository(db: &Database) -> Arc<dyn ConnectionRepository> {
    match db {
        #[cfg(feature = "sql")]
        Database::Sql(db) => Arc::new(sql::SqlConnections::new(db.clone())),
    }
}
