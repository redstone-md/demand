//! Servers: game worlds created from catalogue eggs, owned by one user.

pub mod application;
pub mod domain;
mod infrastructure;
pub(crate) mod presentation;

use voltrs::App;

use crate::app::{Module, Services};
use application::ServerService;

/// The servers services, registered as one piece of state: `ctx.state::<Servers>()`.
pub struct Servers {
    pub service: ServerService,
}

pub struct ServersModule;

#[async_trait::async_trait]
impl Module for ServersModule {
    fn name(&self) -> &'static str {
        "servers"
    }

    #[cfg(feature = "sql")]
    fn migrations(&self) -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
        infrastructure::migrations()
    }

    fn register(&self, app: App, services: &Services) -> App {
        app.state(Servers { service: ServerService::new(infrastructure::servers(services)) })
    }
}
