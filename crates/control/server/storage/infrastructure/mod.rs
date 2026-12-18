//! Storage of the storage module.

#[cfg(feature = "sql")]
mod sql;

use std::sync::Arc;

use crate::app::Services;
use crate::db::Database;
use crate::storage::domain::{PolicyRepository, TargetRepository};

#[cfg(feature = "sql")]
pub use sql::migrations;

pub struct Repositories {
    pub targets: Arc<dyn TargetRepository>,
    pub policies: Arc<dyn PolicyRepository>,
}

pub fn repositories(services: &Services) -> Repositories {
    match &services.db {
        #[cfg(feature = "sql")]
        Database::Sql(db) => Repositories {
            targets: Arc::new(sql::SqlTargets::new(db.clone())),
            policies: Arc::new(sql::SqlPolicies::new(db.clone())),
        },
    }
}
