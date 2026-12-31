//! Storage and DNS providers of the domains module.

pub mod cloudflare;
mod countries;
mod directory;
mod name_servers;
#[cfg(feature = "sql")]
mod sql;
mod ticker;

use std::sync::Arc;

use crate::app::Services;
use crate::db::Database;
use crate::domains::application::Stores;
use crate::domains::domain::{DnsProvider, DnsProviderKind, ProviderFactory};

pub use directory::AppDirectory;
pub use name_servers::Agents;
#[cfg(feature = "sql")]
pub use sql::migrations;
pub use ticker::run;

pub fn repositories(services: &Services) -> Stores {
    match &services.db {
        #[cfg(feature = "sql")]
        Database::Sql(db) => Stores {
            zones: Arc::new(sql::SqlZones::new(db.clone())),
            domains: Arc::new(sql::SqlServerDomains::new(db.clone())),
        },
    }
}

/// Opens the real provider APIs.
pub struct Providers {
    http: reqwest::Client,
}

impl Providers {
    pub fn new(http: reqwest::Client) -> Self {
        Self { http }
    }
}

impl ProviderFactory for Providers {
    fn open(&self, kind: DnsProviderKind, token: &str) -> Box<dyn DnsProvider> {
        match kind {
            DnsProviderKind::Cloudflare => {
                Box::new(cloudflare::Cloudflare::new(self.http.clone(), cloudflare::API, token))
            }
        }
    }
}
