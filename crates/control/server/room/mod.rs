//! Room on machines: whether a server that starts fits beside those that run, who goes to sleep for it, and the
//! limits an owner may set on top; see `docs/domains/servers.md`.

pub mod application;
pub mod domain;
mod infrastructure;
pub(crate) mod presentation;

use std::sync::Arc;

use voltrs::App;

use crate::app::{Module, Services};
use application::RoomService;

/// The room service, registered as one piece of state: `ctx.state::<Room>()`.
pub struct Room {
    pub service: Arc<RoomService>,
}

pub struct RoomModule;

#[async_trait::async_trait]
impl Module for RoomModule {
    fn name(&self) -> &'static str {
        "room"
    }

    #[cfg(feature = "sql")]
    fn migrations(&self) -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
        infrastructure::migrations()
    }

    fn register(&self, app: App, services: &Services) -> App {
        let service = Arc::new(RoomService::new(infrastructure::limits(services)));
        let started = service.clone();
        app.state(Room { service }).on_start(move |app| {
            let service = started.clone();
            async move {
                service.attach(app);
                Ok(())
            }
        })
    }
}
