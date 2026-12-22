//! Packs on SQL databases, and their archives read over HTTP.

mod archive;
#[cfg(feature = "sql")]
mod sql;

use std::sync::Arc;

use crate::app::Services;
use crate::db::Database;
use crate::packs::domain::PackRepository;

pub use archive::{ArchiveReader, Listing};
#[cfg(feature = "sql")]
pub use sql::migrations;

pub fn packs(services: &Services) -> Arc<dyn PackRepository> {
    match &services.db {
        #[cfg(feature = "sql")]
        Database::Sql(db) => Arc::new(sql::SqlPacks::new(db.clone())),
    }
}
