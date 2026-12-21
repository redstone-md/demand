//! Storage of the art module: chosen pictures in the database, Steam's artwork on disk.

mod icon;
#[cfg(feature = "sql")]
mod sql;
mod steam;

use std::sync::Arc;

use crate::app::Services;
use crate::art::domain::ArtRepository;
use crate::db::Database;

#[cfg(feature = "sql")]
pub use sql::migrations;
pub use steam::SteamArt;

/// The picture repository for the configured database.
pub fn art(services: &Services) -> Arc<dyn ArtRepository> {
    match &services.db {
        #[cfg(feature = "sql")]
        Database::Sql(db) => Arc::new(sql::SqlArt::new(db.clone())),
    }
}
