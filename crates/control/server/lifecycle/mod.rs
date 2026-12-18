//! Lifecycle: moves servers between states on their own. It stops servers nobody plays on, releases their
//! machines, and wakes them again; see `docs/domains/lifecycle.md`.

pub mod application;
pub mod domain;
mod infrastructure;

use std::sync::Arc;

use voltrs::App;

use crate::app::{Module, Services};
use application::{IdleService, OnDemandService};

/// The lifecycle services, registered as one piece of state: `ctx.state::<Lifecycle>()`.
pub struct Lifecycle {
    pub idle: Arc<IdleService>,
    pub ondemand: Arc<OnDemandService>,
}

pub struct LifecycleModule;

#[async_trait::async_trait]
impl Module for LifecycleModule {
    fn name(&self) -> &'static str {
        "lifecycle"
    }

    fn register(&self, app: App, _services: &Services) -> App {
        let ondemand = OnDemandService::new();
        let started = ondemand.clone();
        app.state(Lifecycle { idle: Arc::new(IdleService::default()), ondemand })
            .on_start(move |app| {
                let ondemand = started.clone();
                async move {
                    ondemand.attach(app);
                    Ok(())
                }
            })
            .task(infrastructure::run)
    }
}
