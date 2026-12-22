//! Games: the catalogue of Pterodactyl and Pelican eggs that servers are created from.

pub mod application;
pub mod domain;
pub(crate) mod infrastructure;
mod presentation;

use voltrs::{App, AppHandle};

use crate::app::{Module, Services};
use application::{CatalogService, EggFetcher};

/// The games services, registered as one piece of state: `ctx.state::<Games>()`.
pub struct Games {
    pub catalog: CatalogService,
}

pub struct GamesModule;

#[async_trait::async_trait]
impl Module for GamesModule {
    fn name(&self) -> &'static str {
        "games"
    }

    #[cfg(feature = "sql")]
    fn migrations(&self) -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
        infrastructure::migrations()
    }

    fn register(&self, app: App, services: &Services) -> App {
        let fetcher = EggFetcher::new().expect("the HTTP client builds with static settings");
        app.state(Games {
            catalog: CatalogService::new(infrastructure::eggs(services), fetcher, crate::art::service(services)),
        })
        .on_start(|app: AppHandle| async move { app.state::<Games>().catalog.seed(infrastructure::BUILTIN_EGGS).await })
    }
}
