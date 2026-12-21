//! Bridges: an always-on machine of the owner listens for a server that runs elsewhere, relays players to
//! it and wakes it when they knock. Off by default. See `docs/domains/bridges.md`.

pub mod application;
pub mod domain;
mod infrastructure;
pub(crate) mod presentation;

use std::sync::Arc;

use voltrs::App;

use crate::app::{Module, Services};
use crate::machines::Machines;
use crate::servers::Servers;
use crate::storage::Storage;
use application::BridgeService;

/// The bridges services, registered as one piece of state: `ctx.state::<Bridges>()`.
pub struct Bridges {
    pub service: Arc<BridgeService>,
}

pub struct BridgesModule;

#[async_trait::async_trait]
impl Module for BridgesModule {
    fn name(&self) -> &'static str {
        "bridges"
    }

    #[cfg(feature = "sql")]
    fn migrations(&self) -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
        infrastructure::migrations()
    }

    fn register(&self, app: App, services: &Services) -> App {
        let service = BridgeService::new(infrastructure::bridges(services), services.config.bridge_tunnel_port);
        let started = service.clone();
        app.state(Bridges { service }).on_start(move |app| {
            let service = started.clone();
            async move {
                service.attach(app.clone());
                app.state::<Servers>().service.set_bridges(service.clone());
                if let Some(storage) = &app.state::<Storage>().service {
                    storage.set_job_observer(service.clone());
                }
                app.state::<Machines>().service.set_agent_observer(service);
                Ok(())
            }
        })
    }
}
