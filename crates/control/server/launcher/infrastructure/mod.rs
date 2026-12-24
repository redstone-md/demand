//! The launcher's records on SQL databases, its files on disk, and the sites files come from.

mod ftb;
#[cfg(feature = "sql")]
mod sql;
mod store;
mod web;

use std::sync::Arc;

use crate::app::Services;
use crate::db::Database;
use crate::launcher::application::DigestBook;
use crate::launcher::domain::{LauncherServerRepository, PlayerRepository};

pub use ftb::Ftb;
#[cfg(feature = "sql")]
pub use sql::migrations;
pub use store::Store;
pub use web::{Web, unpack};

pub struct Records {
    pub players: Arc<dyn PlayerRepository>,
    pub servers: Arc<dyn LauncherServerRepository>,
    pub digests: Arc<dyn DigestBook>,
}

pub fn records(services: &Services) -> Records {
    match &services.db {
        #[cfg(feature = "sql")]
        Database::Sql(db) => Records {
            players: Arc::new(sql::SqlPlayers::new(db.clone())),
            servers: Arc::new(sql::SqlServers::new(db.clone())),
            digests: Arc::new(sql::SqlDigests::new(db.clone())),
        },
    }
}
