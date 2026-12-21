//! Libraries: groups of servers of which only so many run at a time. A start in a full library swaps out a
//! server nobody plays on; see `docs/domains/servers.md`.

pub mod application;
pub mod domain;
mod infrastructure;
pub(crate) mod presentation;

use std::sync::Arc;

use voltrs::App;

use crate::app::{Module, Services};
use application::LibraryService;

/// The libraries service, registered as one piece of state: `ctx.state::<Libraries>()`.
pub struct Libraries {
    pub service: Arc<LibraryService>,
}

pub struct LibrariesModule;

#[async_trait::async_trait]
impl Module for LibrariesModule {
    fn name(&self) -> &'static str {
        "libraries"
    }

    #[cfg(feature = "sql")]
    fn migrations(&self) -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
        infrastructure::migrations()
    }

    fn register(&self, app: App, services: &Services) -> App {
        let service = Arc::new(LibraryService::new(infrastructure::libraries(services)));
        let started = service.clone();
        app.state(Libraries { service }).on_start(move |app| {
            let service = started.clone();
            async move {
                service.attach(app);
                Ok(())
            }
        })
    }
}
