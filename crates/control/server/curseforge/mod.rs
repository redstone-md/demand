//! CurseForge's catalogue of Minecraft content through its official API, for modpacks, worlds and whatever
//! else another module installs. Each instance uses a key of its own: `CURSEFORGE_API_KEY`, or one an admin
//! enters, which is stored sealed. Without a key every call answers with `NO_KEY`.

pub mod application;
pub mod domain;
mod infrastructure;
pub mod presentation;

use std::path::Path;
use std::sync::Arc;

use voltrs::{App, log};

use crate::app::{Module, Services};
use crate::clouds::application::Sealer;
use application::CurseForgeService;
use infrastructure::Api;

/// The CurseForge client, registered as one piece of state: `ctx.state::<CurseForge>()`.
pub struct CurseForge {
    pub service: Arc<CurseForgeService>,
}

pub struct CurseForgeModule;

#[async_trait::async_trait]
impl Module for CurseForgeModule {
    fn name(&self) -> &'static str {
        "curseforge"
    }

    fn register(&self, app: App, services: &Services) -> App {
        let config = &services.config;
        let sealer = Sealer::load(config.master_key.as_deref(), Path::new(&config.master_key_file))
            .inspect_err(|error| log::error(&format!("a CurseForge key cannot be stored: {}", error.message())))
            .ok();
        let service = CurseForgeService::new(
            Api::new(config.curseforge_api_url.as_deref()),
            crate::auth::settings(services),
            sealer,
            config.curseforge_api_key.clone(),
        );
        app.state(CurseForge { service: Arc::new(service) })
    }
}
