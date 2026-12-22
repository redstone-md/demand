//! Storage of the setup module.

#[cfg(feature = "sql")]
mod sql;

use std::sync::Arc;

use crate::app::Services;
use crate::db::Database;
use crate::setup::domain::{MarkRepository, SetupRepository};

#[cfg(feature = "sql")]
pub use sql::migrations;

pub struct Stores {
    pub setup: Arc<dyn SetupRepository>,
    pub marks: Arc<dyn MarkRepository>,
}

pub fn stores(services: &Services) -> Stores {
    match &services.db {
        #[cfg(feature = "sql")]
        Database::Sql(db) => {
            Stores { setup: Arc::new(sql::SqlSetup::new(db.clone())), marks: Arc::new(sql::SqlMarks::new(db.clone())) }
        }
    }
}
