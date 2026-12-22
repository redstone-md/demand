//! Heads of Minecraft players for lists of names: cut from the player's skin by this panel, so a browser asks
//! no other site, and drawn when a player has none. See `docs/domains/servers.md#player-heads`.

mod application;
mod domain;
mod infrastructure;
mod presentation;

use std::path::Path;
use std::sync::Arc;

use voltrs::App;

use crate::app::{Module, Services};
use application::HeadService;
use infrastructure::{Mojang, Shelf};

/// Registered as state: `ctx.state::<Heads>()`.
pub struct Heads {
    pub(crate) service: Arc<HeadService>,
}

pub struct HeadsModule;

impl Module for HeadsModule {
    fn name(&self) -> &'static str {
        "heads"
    }

    fn register(&self, app: App, services: &Services) -> App {
        let config = &services.config;
        let mojang = config.player_heads.then(|| {
            let mojang = Mojang::new().expect("the HTTP client builds with static settings");
            Arc::new(mojang) as Arc<dyn application::Skins>
        });
        let shelf = Shelf::new(Path::new(&config.art_cache_dir).join("heads"));
        app.state(Heads { service: Arc::new(HeadService::new(mojang, shelf)) })
    }
}
