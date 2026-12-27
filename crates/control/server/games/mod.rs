//! Games: the catalogue of Pterodactyl and Pelican eggs that servers are created from.

pub mod application;
pub mod domain;
pub(crate) mod infrastructure;
mod presentation;

use std::sync::Arc;

use voltrs::{App, AppHandle};

use crate::app::{Module, Services};
use crate::servers::Servers;
use application::{CatalogService, EggFetcher};

pub use infrastructure::{COMMON_GUIDE, guide};

/// The games services, registered as one piece of state: `ctx.state::<Games>()`.
pub struct Games {
    pub catalog: Arc<CatalogService>,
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
            catalog: Arc::new(CatalogService::new(
                infrastructure::eggs(services),
                fetcher,
                crate::art::service(services),
            )),
        })
        .on_start(|app: AppHandle| async move {
            let catalog = &app.state::<Games>().catalog;
            app.state::<Servers>().service.set_games(catalog.clone());
            catalog.seed(infrastructure::BUILTIN_EGGS).await
        })
    }
}

/// The built-in egg with this id, for tests of what relies on it.
#[cfg(test)]
pub fn builtin_egg(id: &str) -> demand_eggs::Egg {
    let eggs = infrastructure::BUILTIN_EGGS.iter().map(|source| demand_eggs::Egg::parse(source).expect("it is valid"));
    eggs.into_iter().find(|egg| egg.id.to_string() == id).expect("it is built in")
}
