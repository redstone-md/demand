//! Machines: the computers that run games through `demand-agent`, enrolled with one-time tokens and
//! connected through the agent gateway.

pub mod application;
pub mod domain;
mod infrastructure;
pub(crate) mod presentation;

use std::sync::Arc;

use voltrs::App;

use crate::app::{Module, Services};
use application::MachineService;

/// The machines services, registered as one piece of state: `ctx.state::<Machines>()`.
pub struct Machines {
    pub service: Arc<MachineService>,
    /// The port the gateway listens on.
    pub port: u16,
}

/// The service on its own, for the command line of a running instance: it knows no connections.
pub(crate) fn service(services: &Services) -> Arc<MachineService> {
    let stores = infrastructure::repositories(services);
    let gateway_url = services.config.gateway_url.clone();
    MachineService::new(stores.machines, stores.tokens, stores.authorities, stores.samples, gateway_url)
}

pub struct MachinesModule;

#[async_trait::async_trait]
impl Module for MachinesModule {
    fn name(&self) -> &'static str {
        "machines"
    }

    #[cfg(feature = "sql")]
    fn migrations(&self) -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
        let mut migrations = infrastructure::migrations();
        migrations.extend(crate::clouds::migrations());
        migrations
    }

    fn register(&self, app: App, services: &Services) -> App {
        let service = service(services);
        // Clouds power machines, so they are wired here: the fleet wakes cloud machines through them.
        let app = crate::clouds::register(app, services, service.clone());
        app.state(Machines { service, port: services.config.gateway_port })
            .task(infrastructure::gateway::run)
            .task(infrastructure::pruning::run)
    }
}
