//! Heads of Minecraft players for lists of names: cut from the player's skin by this panel, so a browser asks
//! no other site, and drawn when a player has none. See `docs/domains/servers.md#player-heads`.

mod application;
mod domain;
mod infrastructure;
mod presentation;

use std::path::Path;
use std::sync::Arc;

use bytes::Bytes;
use voltrs::App;

use crate::app::{Module, Services};
use crate::launcher::Launcher;
use crate::launcher::application::DefaultSkins;
use application::HeadService;
use infrastructure::{Mojang, Shelf};

/// Registered as state: `ctx.state::<Heads>()`.
pub struct Heads {
    pub(crate) service: Arc<HeadService>,
}

/// Players of the launcher look like the Minecraft account of the same name until they choose a skin.
#[async_trait::async_trait]
impl DefaultSkins for Heads {
    async fn skin(&self, name: &str) -> Option<(String, bool)> {
        self.service.skin(name).await.map(|skin| (skin.sha256, skin.slim))
    }

    async fn picture(&self, sha256: &str) -> Option<Bytes> {
        self.service.skin_file(sha256).await
    }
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
        let service = Arc::new(HeadService::new(mojang, shelf));
        let skins = Arc::new(Heads { service: service.clone() });
        app.state(Heads { service }).on_start(move |app| {
            let skins = skins.clone();
            async move {
                app.state::<Launcher>().service.set_default_skins(skins);
                Ok(())
            }
        })
    }
}
