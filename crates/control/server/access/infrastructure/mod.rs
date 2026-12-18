//! Storage of the access module.

#[cfg(feature = "sql")]
mod sql;

use std::sync::Arc;

use crate::access::domain::{GrantRepository, InviteRepository};
use crate::app::Services;
use crate::db::Database;

#[cfg(feature = "sql")]
pub use sql::migrations;

pub struct Stores {
    pub grants: Arc<dyn GrantRepository>,
    pub invites: Arc<dyn InviteRepository>,
}

impl Stores {
    pub fn new(services: &Services) -> Self {
        match &services.db {
            #[cfg(feature = "sql")]
            Database::Sql(db) => Self {
                grants: Arc::new(sql::SqlGrants::new(db.clone())),
                invites: Arc::new(sql::SqlInvites::new(db.clone())),
            },
        }
    }
}
