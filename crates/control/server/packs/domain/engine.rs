//! What a server runs, told by its files.

use serde::{Deserialize, Serialize};

use super::{Loader, Runtime, java_for};

/// The game and its loader; a server without mods has none.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Engine {
    pub loader: Option<Loader>,
    #[serde(default)]
    pub loader_version: String,
    pub game_version: String,
}

impl Engine {
    pub fn java(&self) -> u32 {
        java_for(&self.game_version)
    }

    /// Such as `NeoForge 21.1.95 1.21.1`.
    pub fn label(&self) -> String {
        match self.loader {
            Some(loader) => format!("{} {} {}", loader.as_str(), self.loader_version, self.game_version),
            None => self.game_version.clone(),
        }
    }
}

impl From<Runtime> for Engine {
    fn from(runtime: Runtime) -> Self {
        Self {
            loader: Some(runtime.loader),
            loader_version: runtime.loader_version,
            game_version: runtime.game_version,
        }
    }
}
