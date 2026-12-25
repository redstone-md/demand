//! CurseForge's catalogue of Minecraft content through its official API, for modpacks, worlds and whatever
//! else another module installs. The key is `CURSEFORGE_API_KEY`, else one an admin enters, which is
//! stored sealed, else the one official builds carry. Without a key every call answers with `NO_KEY`.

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

/// Official builds get it from a CI secret. It has a name of its own, so that a key somebody runs Demand with is
/// never compiled in by accident.
const BUILT_IN: Option<&str> = option_env!("DEMAND_BUILT_IN_CURSEFORGE_KEY");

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
            BUILT_IN,
        );
        app.state(CurseForge { service: Arc::new(service) })
    }
}
