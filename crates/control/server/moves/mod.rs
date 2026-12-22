//! Moves: where a server's data is, how it gets from machine to machine, and the spare copies it starts from when
//! its machine is gone; see `docs/domains/moves.md`.

pub mod application;
pub mod domain;
mod infrastructure;
pub(crate) mod presentation;

use std::sync::Arc;

use voltrs::App;

use crate::app::{Module, Services};
use crate::machines::Machines;
use crate::servers::Servers;
use application::MoveService;

/// The moves service, registered as one piece of state: `ctx.state::<Moves>()`.
pub struct Moves {
    pub service: Arc<MoveService>,
}

pub struct MovesModule;

#[async_trait::async_trait]
impl Module for MovesModule {
    fn name(&self) -> &'static str {
        "moves"
    }

    #[cfg(feature = "sql")]
    fn migrations(&self) -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
        infrastructure::migrations()
    }

    fn register(&self, app: App, services: &Services) -> App {
        let service = MoveService::new(infrastructure::homes(services));
        let started = service.clone();
        let app = app.task(infrastructure::run);
        app.state(Moves { service }).on_start(move |app| {
            let service = started.clone();
            async move {
                app.state::<Machines>().service.add_agent_observer(service.clone());
                app.state::<Machines>().service.add_stop_observer(service.clone());
                app.state::<Servers>().service.set_home_book(service.clone());
                service.attach(app);
                Ok(())
            }
        })
    }
}
