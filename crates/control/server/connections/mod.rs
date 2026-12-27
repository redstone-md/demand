//! AI apps connected to an account over OAuth 2.1, such as ChatGPT: they register themselves, the person approves
//! them on a page of the panel, and the tokens they get open the MCP endpoint and nothing else.
//! See `docs/api.md`.

pub mod application;
pub mod domain;
mod infrastructure;
pub mod presentation;

use voltrs::App;

use crate::app::{Module, Services};
use application::ConnectionService;

/// The connections service, registered as one piece of state: `ctx.state::<Connections>()`.
pub struct Connections {
    pub service: ConnectionService,
}

pub struct ConnectionsModule;

#[async_trait::async_trait]
impl Module for ConnectionsModule {
    fn name(&self) -> &'static str {
        "connections"
    }

    #[cfg(feature = "sql")]
    fn migrations(&self) -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
        infrastructure::migrations()
    }

    fn register(&self, app: App, services: &Services) -> App {
        let repository = infrastructure::repository(&services.db);
        app.state(Connections { service: ConnectionService::new(repository, services.config.app_url.clone()) })
    }
}
