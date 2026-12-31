//! Domains: optional DNS management. An owner connects a zone they own and Demand keeps an A or AAAA
//! record, plus SRV records where the game uses them, for each server named in it. See
//! `docs/domains/domains.md`.

pub mod application;
pub mod domain;
mod infrastructure;
pub mod presentation;

use std::path::Path;
use std::sync::Arc;

use voltrs::prelude::*;
use voltrs::{App, log};

use crate::app::{Module, Services};
use crate::clouds::application::Sealer;
use application::DomainService;
use infrastructure::{Agents, AppDirectory, Providers};

/// The domains services, registered as one piece of state: `ctx.state::<Domains>()`.
pub struct Domains {
    /// `None` when the master key cannot be loaded; the Domains page then says why.
    pub service: Option<Arc<DomainService>>,
}

impl Domains {
    pub fn service(&self) -> Result<&Arc<DomainService>> {
        self.service.as_ref().ok_or_else(|| Error::internal(DISABLED))
    }
}

const DISABLED: &str = "Domains are off on this instance: its master key cannot be loaded. See the server log.";
/// Provider APIs answer within seconds; a stuck call must not hold the reconciler.
const API_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(20);

pub struct DomainsModule;

#[async_trait::async_trait]
impl Module for DomainsModule {
    fn name(&self) -> &'static str {
        "domains"
    }

    #[cfg(feature = "sql")]
    fn migrations(&self) -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
        infrastructure::migrations()
    }

    fn register(&self, app: App, services: &Services) -> App {
        let config = &services.config;
        let sealer = match Sealer::load(config.master_key.as_deref(), Path::new(&config.master_key_file)) {
            Ok(sealer) => sealer,
            Err(error) => {
                log::error(&format!("domains are off: {}", error.message()));
                return app.state(Domains { service: None });
            }
        };
        let http = match reqwest::Client::builder().timeout(API_TIMEOUT).build() {
            Ok(http) => http,
            Err(error) => {
                log::error(&format!("domains are off: cannot build the HTTP client: {error}"));
                return app.state(Domains { service: None });
            }
        };
        let stores = infrastructure::repositories(services);
        let service = Arc::new(DomainService::new(stores, sealer, Arc::new(Providers::new(http.clone()))));
        let started = service.clone();
        app.state(Domains { service: Some(service) })
            .on_start(move |app| {
                let (service, http) = (started.clone(), http.clone());
                async move {
                    service.attach(Arc::new(AppDirectory::new(app.clone())), Arc::new(Agents::new(app, http)));
                    Ok(())
                }
            })
            .task(infrastructure::run)
    }
}
