//! Icons, covers and banners of games and servers: Steam's artwork for the games Demand knows, kept on this
//! instance, and the pictures or designs people choose instead. See `docs/domains/games.md`.

pub mod application;
pub mod domain;
mod infrastructure;
mod presentation;

use std::sync::Arc;

use voltrs::App;

use crate::app::{Module, Services};
use application::ArtService;
use infrastructure::SteamArt;

/// Registered as state: `ctx.state::<Art>()`.
pub struct Art {
    pub service: Arc<ArtService>,
    /// `None` when `GAME_ART` is off.
    pub(crate) steam: Option<SteamArt>,
}

/// The choices of pictures, for other modules that show or remove servers and eggs.
pub fn service(services: &Services) -> Arc<ArtService> {
    Arc::new(ArtService::new(infrastructure::art(services), services.config.game_art))
}

pub struct ArtModule;

#[async_trait::async_trait]
impl Module for ArtModule {
    fn name(&self) -> &'static str {
        "art"
    }

    #[cfg(feature = "sql")]
    fn migrations(&self) -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
        infrastructure::migrations()
    }

    fn register(&self, app: App, services: &Services) -> App {
        let config = &services.config;
        let steam = config
            .game_art
            .then(|| SteamArt::new(&config.art_cache_dir).expect("the HTTP client builds with static settings"));
        app.state(Art { service: service(services), steam })
    }
}
