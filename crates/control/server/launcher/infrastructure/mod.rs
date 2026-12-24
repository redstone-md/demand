//! The launcher's records on SQL databases, its files on disk, and the sites files come from.

mod ftb;
#[cfg(feature = "sql")]
mod sql;
mod store;
mod web;

use std::sync::Arc;

use crate::app::Services;
use crate::auth::domain::SettingRepository;
use crate::db::Database;
use crate::launcher::application::DigestBook;
use crate::launcher::domain::{LauncherServerRepository, PlayerRepository, TextureRepository};

pub use ftb::Ftb;
#[cfg(feature = "sql")]
pub use sql::migrations;
pub use store::Store;
pub use web::{Web, unpack};

pub struct Records {
    pub players: Arc<dyn PlayerRepository>,
    pub servers: Arc<dyn LauncherServerRepository>,
    pub digests: Arc<dyn DigestBook>,
    pub textures: Arc<dyn TextureRepository>,
    pub settings: Arc<dyn SettingRepository>,
}

pub fn records(services: &Services) -> Records {
    match &services.db {
        #[cfg(feature = "sql")]
        Database::Sql(db) => Records {
            players: Arc::new(sql::SqlPlayers::new(db.clone())),
            servers: Arc::new(sql::SqlServers::new(db.clone())),
            digests: Arc::new(sql::SqlDigests::new(db.clone())),
            textures: Arc::new(sql::SqlTextures::new(db.clone())),
            settings: crate::auth::settings(services),
        },
    }
}
