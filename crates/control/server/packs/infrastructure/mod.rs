//! Packs on SQL databases, and their archives read over HTTP.

mod archive;
mod ftb;
#[cfg(feature = "sql")]
mod sql;
mod technic;
mod uploads;

use std::sync::Arc;

use crate::app::Services;
use crate::db::Database;
use crate::packs::domain::PackRepository;

pub use archive::{ArchiveReader, Listing, read_local};
pub use ftb::Ftb;
#[cfg(feature = "sql")]
pub use sql::migrations;
pub use technic::Technic;
pub use uploads::Uploads;

pub fn packs(services: &Services) -> Arc<dyn PackRepository> {
    match &services.db {
        #[cfg(feature = "sql")]
        Database::Sql(db) => Arc::new(sql::SqlPacks::new(db.clone())),
    }
}
