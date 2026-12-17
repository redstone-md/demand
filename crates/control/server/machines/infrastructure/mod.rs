//! Storage of the machines module, and the gateway agents connect to.

pub mod gateway;
pub mod pruning;
#[cfg(feature = "sql")]
mod sql;

use std::sync::Arc;

use crate::app::Services;
use crate::db::Database;
use crate::machines::domain::{AuthorityRepository, MachineRepository, SampleRepository, TokenRepository};

#[cfg(feature = "sql")]
pub use sql::migrations;

/// The repositories of the machines module for the configured database.
pub struct Repositories {
    pub machines: Arc<dyn MachineRepository>,
    pub tokens: Arc<dyn TokenRepository>,
    pub authorities: Arc<dyn AuthorityRepository>,
    pub samples: Arc<dyn SampleRepository>,
}

pub fn repositories(services: &Services) -> Repositories {
    match &services.db {
        #[cfg(feature = "sql")]
        Database::Sql(db) => Repositories {
            machines: Arc::new(sql::SqlMachines::new(db.clone())),
            tokens: Arc::new(sql::SqlTokens::new(db.clone())),
            authorities: Arc::new(sql::SqlAuthority::new(db.clone())),
            samples: Arc::new(sql::SqlSamples::new(db.clone())),
        },
    }
}
