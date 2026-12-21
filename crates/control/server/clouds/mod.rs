//! Clouds: accounts an owner connects, and machines Demand creates in them and powers on demand. Part of
//! compute with machines, which registers this module so that the fleet can wake cloud machines.

pub mod application;
pub mod domain;
mod infrastructure;
pub mod presentation;

use std::path::Path;
use std::sync::Arc;

use voltrs::{App, log};

use crate::app::Services;
use crate::machines::application::MachineService;
use application::{CloudService, Endpoints, Sealer, Stores};

#[cfg(feature = "sql")]
pub use infrastructure::migrations;

/// The clouds services, registered as one piece of state: `ctx.state::<Clouds>()`.
pub struct Clouds {
    /// `None` when the master key cannot be loaded; cloud pages then say why.
    pub service: Option<Arc<CloudService>>,
}

pub fn register(app: App, services: &Services, fleet: Arc<MachineService>) -> App {
    let config = &services.config;
    let sealer = match Sealer::load(config.master_key.as_deref(), Path::new(&config.master_key_file)) {
        Ok(sealer) => sealer,
        Err(error) => {
            log::error(&format!("clouds are off: {}", error.message()));
            return app.state(Clouds { service: None });
        }
    };
    let stores = infrastructure::repositories(services);
    let stores =
        Stores { accounts: stores.accounts, machines: stores.machines, usage: stores.usage, budgets: stores.budgets };
    let service = Arc::new(CloudService::new(
        stores,
        sealer,
        fleet.clone(),
        config.agent_download_url.clone(),
        Endpoints { ec2: config.ec2_endpoint.clone(), gcp: config.gcp_endpoint.clone() },
    ));
    fleet.set_waker(service.clone());
    fleet.set_provisioner(service.clone());
    app.state(Clouds { service: Some(service) })
}
