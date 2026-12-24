//! Jobs: what Demand is doing with servers right now, on record, so a restart of Demand does not leave a server
//! stopped that was to come back or a machine running that was to go; see `docs/domains/lifecycle.md`.

pub mod application;
pub mod domain;
mod infrastructure;

use std::sync::Arc;

use voltrs::App;

use crate::app::{Module, Services};
use crate::storage::Storage;
use application::JobService;

/// The records of jobs in progress, registered as one piece of state: `ctx.state::<Jobs>()`.
pub struct Jobs {
    pub service: Arc<JobService>,
}

pub struct JobsModule;

#[async_trait::async_trait]
impl Module for JobsModule {
    fn name(&self) -> &'static str {
        "jobs"
    }

    #[cfg(feature = "sql")]
    fn migrations(&self) -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
        infrastructure::migrations()
    }

    fn register(&self, app: App, services: &Services) -> App {
        let service = Arc::new(JobService::new(infrastructure::jobs(services)));
        let started = service.clone();
        app.state(Jobs { service }).on_start(move |app| {
            let service = started.clone();
            async move {
                if let Some(storage) = &app.state::<Storage>().service {
                    storage.set_records(service.clone());
                }
                service.attach(app).await
            }
        })
    }
}
