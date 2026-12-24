//! What a server's owner chose for the launcher.

use async_trait::async_trait;
use voltrs::Result;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LauncherServer {
    pub server_id: String,
    pub owner_id: String,
    /// Listed in the launcher, and open to its players only.
    pub enabled: bool,
    pub description: String,
    /// Players may add mods of their own.
    pub own_mods: bool,
    /// The launcher's Play starts the server while it sleeps.
    pub starts: bool,
    /// Whether the server asked Mojang about its players before the launcher; `None` when that is not known.
    pub online_before: Option<bool>,
    /// The next start puts `online_before` back.
    pub restore: bool,
    /// Where players reached it last, for while its machine is off.
    pub address: Option<String>,
}

#[async_trait]
pub trait LauncherServerRepository: Send + Sync {
    async fn get(&self, server_id: &str) -> Result<Option<LauncherServer>>;
    async fn enabled(&self) -> Result<Vec<LauncherServer>>;
    async fn save(&self, server: &LauncherServer) -> Result<()>;
    async fn delete(&self, server_id: &str) -> Result<()>;
}
