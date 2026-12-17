//! Storage of the machines module, and the gateway agents connect to.

pub mod gateway;
#[cfg(feature = "sql")]
mod sql;

use std::sync::Arc;

use crate::app::Services;
use crate::db::Database;
use crate::machines::domain::{AuthorityRepository, MachineRepository, TokenRepository};

#[cfg(feature = "sql")]
pub use sql::migrations;

/// The repositories of the machines module for the configured database.
pub fn repositories(
    services: &Services,
) -> (Arc<dyn MachineRepository>, Arc<dyn TokenRepository>, Arc<dyn AuthorityRepository>) {
    match &services.db {
        #[cfg(feature = "sql")]
        Database::Sql(db) => (
            Arc::new(sql::SqlMachines::new(db.clone())),
            Arc::new(sql::SqlTokens::new(db.clone())),
            Arc::new(sql::SqlAuthority::new(db.clone())),
        ),
    }
}
