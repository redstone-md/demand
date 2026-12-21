//! Crashes: what each server's last failures looked like, and what they mean. See `docs/domains/servers.md`.

pub mod application;
pub mod domain;
mod infrastructure;
pub mod presentation;

use std::sync::Arc;

use voltrs::App;

use crate::app::{Module, Services};
use crate::machines::Machines;
use application::CrashService;

/// The crash records, registered as one piece of state: `ctx.state::<Crashes>()`.
pub struct Crashes {
    pub service: Arc<CrashService>,
}

pub struct CrashesModule;

#[async_trait::async_trait]
impl Module for CrashesModule {
    fn name(&self) -> &'static str {
        "crashes"
    }

    #[cfg(feature = "sql")]
    fn migrations(&self) -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
        infrastructure::migrations()
    }

    fn register(&self, app: App, services: &Services) -> App {
        let service = CrashService::new(infrastructure::crashes(services));
        let started = service.clone();
        app.state(Crashes { service }).on_start(move |app| {
            let service = started.clone();
            async move {
                app.state::<Machines>().service.set_crash_observer(service.clone());
                service.attach(app);
                Ok(())
            }
        })
    }
}
