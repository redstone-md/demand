//! Lifecycle: moves servers between states on their own. It stops servers nobody plays on, releases their
//! machines and wakes them again, and restarts crashed ones; see `docs/domains/lifecycle.md`.

pub mod application;
pub mod domain;
mod infrastructure;

use std::sync::Arc;

use voltrs::App;

use crate::app::{Module, Services};
use crate::machines::Machines;
use application::{IdleService, OnDemandService, RestartService};

/// The lifecycle services, registered as one piece of state: `ctx.state::<Lifecycle>()`.
pub struct Lifecycle {
    pub idle: Arc<IdleService>,
    pub ondemand: Arc<OnDemandService>,
    pub restarts: Arc<RestartService>,
}

pub struct LifecycleModule;

#[async_trait::async_trait]
impl Module for LifecycleModule {
    fn name(&self) -> &'static str {
        "lifecycle"
    }

    fn register(&self, app: App, _services: &Services) -> App {
        let ondemand = OnDemandService::new();
        let restarts = RestartService::new();
        let started = (ondemand.clone(), restarts.clone());
        app.state(Lifecycle { idle: Arc::new(IdleService::default()), ondemand, restarts })
            .on_start(move |app| {
                let (ondemand, restarts) = started.clone();
                async move {
                    app.state::<Machines>().service.add_stop_observer(restarts.clone());
                    restarts.attach(app.clone());
                    ondemand.attach(app);
                    Ok(())
                }
            })
            .task(infrastructure::run)
    }
}
