//! Use cases of the plugins tab: what a server can load, the jars in its content folder, catalog search,
//! installs as background jobs, and enabling, disabling, removing and uploading jars.

mod install;
mod installed;
mod jobs;
mod manage;
mod target;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use moka::sync::Cache;

pub use install::InstallRequest;
pub use installed::{DISABLED, Installed, InstalledList};
pub use jobs::PluginJob;
pub use manage::DependencyPreview;
pub use target::{Target, configured_version};

use crate::plugins::infrastructure::Modrinth;
use jobs::Jobs;

pub struct PluginService {
    catalog: Modrinth,
    /// SHA-1 of jars by server, file name, size and modification time.
    digests: Cache<String, String>,
    /// Game versions read from a server's files, so a page reload does not ask the agent each time.
    game_versions: Cache<String, Option<String>>,
    jobs: Jobs,
    /// One install runs per server at a time, so a dependency two installs share is fetched once.
    queues: Mutex<HashMap<String, Arc<tokio::sync::Mutex<()>>>>,
}

impl Default for PluginService {
    fn default() -> Self {
        Self::new(Modrinth::new())
    }
}

impl PluginService {
    pub fn new(catalog: Modrinth) -> Self {
        Self {
            catalog,
            digests: Cache::builder().max_capacity(50_000).time_to_idle(Duration::from_secs(24 * 3600)).build(),
            game_versions: Cache::builder().max_capacity(10_000).time_to_live(Duration::from_secs(60)).build(),
            jobs: Jobs::default(),
            queues: Mutex::default(),
        }
    }

    pub fn catalog(&self) -> &Modrinth {
        &self.catalog
    }

    /// The server's install jobs, running and recently finished.
    pub fn jobs(&self, server_id: &str) -> Vec<PluginJob> {
        self.jobs.of_server(server_id)
    }

    fn queue(&self, server_id: &str) -> Arc<tokio::sync::Mutex<()>> {
        let mut queues = self.queues.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        queues.entry(server_id.to_owned()).or_default().clone()
    }
}
