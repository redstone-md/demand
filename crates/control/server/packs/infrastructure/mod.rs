//! Packs on SQL databases, and their archives read over HTTP.

mod archive;
mod compose;
mod ftb;
#[cfg(feature = "sql")]
mod sql;
mod technic;
mod uploads;

use std::sync::Arc;

use crate::app::Services;
use crate::db::Database;
use crate::packs::domain::{LibraryRepository, PackRepository};

pub use archive::{ArchiveReader, Listing, read_local};
pub use compose::finish_pack;
pub use ftb::Ftb;
#[cfg(feature = "sql")]
pub use sql::migrations;
pub use technic::Technic;
pub use uploads::Uploads;

pub fn library(services: &Services) -> Arc<dyn LibraryRepository> {
    match &services.db {
        #[cfg(feature = "sql")]
        Database::Sql(db) => Arc::new(sql::SqlLibrary::new(db.clone())),
    }
}

pub fn packs(services: &Services) -> Arc<dyn PackRepository> {
    match &services.db {
        #[cfg(feature = "sql")]
        Database::Sql(db) => Arc::new(sql::SqlPacks::new(db.clone())),
    }
}
