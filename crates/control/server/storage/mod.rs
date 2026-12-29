//! Storage: where owners keep server snapshots, each server's backup settings, and the snapshot and restore
//! jobs the server's agent runs against that storage. See `docs/domains/storage.md`.

pub mod application;
pub mod config;
pub mod domain;
mod infrastructure;
mod oauth;
pub(crate) mod presentation;
mod sts;

use std::path::Path;
use std::sync::Arc;

use voltrs::prelude::*;
use voltrs::{App, log};

use crate::app::{Module, Services};
use crate::clouds::application::Sealer;
use crate::machines::Machines;
use application::StorageService;

/// The storage services, registered as one piece of state: `ctx.state::<Storage>()`.
pub struct Storage {
    /// `None` when the master key cannot be loaded; storage pages then say why.
    pub service: Option<Arc<StorageService>>,
}

impl Storage {
    pub fn service(&self) -> Result<&Arc<StorageService>> {
        self.service.as_ref().ok_or_else(|| Error::internal(DISABLED))
    }

    /// Whether the server backs up somewhere; never while backups are off here.
    pub async fn has_target(&self, server_id: &str) -> Result<bool> {
        match &self.service {
            Some(storage) => storage.has_target(server_id).await,
            None => Ok(false),
        }
    }

    /// `StorageService::has_remote_target`; never while backups are off here.
    pub async fn has_remote_target(&self, server_id: &str) -> Result<bool> {
        match &self.service {
            Some(storage) => storage.has_remote_target(server_id).await,
            None => Ok(false),
        }
    }
}

const DISABLED: &str = "Backups are off on this instance: its master key cannot be loaded. See the server log.";

pub struct StorageModule;

#[async_trait::async_trait]
impl Module for StorageModule {
    fn name(&self) -> &'static str {
        "storage"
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
                log::error(&format!("backups are off: {}", error.message()));
                return app.state(Storage { service: None });
            }
        };
        let stores = infrastructure::repositories(services);
        let service = StorageService::new(stores, sealer, &config.storage, &config.app_url);
        let started = service.clone();
        app.state(Storage { service: Some(service) }).task(infrastructure::run).on_start(move |app| {
            let service = started.clone();
            async move {
                service.attach(app.state::<Machines>().service.clone());
                Ok(())
            }
        })
    }
}
