//! Storage of the games module.

mod builtin;
#[cfg(feature = "sql")]
mod sql;

use std::sync::Arc;

use crate::app::Services;
use crate::db::Database;
use crate::games::domain::EggRepository;

pub use builtin::{BUILTIN_EGGS, COMMON_GUIDE, guide};
#[cfg(feature = "sql")]
pub use sql::migrations;

/// The egg repository for the configured database.
pub fn eggs(services: &Services) -> Arc<dyn EggRepository> {
    match &services.db {
        #[cfg(feature = "sql")]
        Database::Sql(db) => Arc::new(sql::SqlEggs::new(db.clone())),
    }
}
