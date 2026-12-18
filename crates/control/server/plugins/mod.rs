//! Plugins and mods: the Plugins tab of a server, backed by Modrinth's catalog and the server's agent.

pub mod application;
pub mod domain;
mod infrastructure;
mod presentation;

use std::sync::Arc;

use voltrs::App;

use crate::app::{Module, Services};
use application::PluginService;

/// The plugins services, registered as one piece of state: `ctx.state::<Plugins>()`.
pub struct Plugins {
    pub service: Arc<PluginService>,
}

pub struct PluginsModule;

#[async_trait::async_trait]
impl Module for PluginsModule {
    fn name(&self) -> &'static str {
        "plugins"
    }

    fn register(&self, app: App, _services: &Services) -> App {
        app.state(Plugins { service: Arc::new(PluginService::default()) })
    }
}
