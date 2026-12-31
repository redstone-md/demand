//! What a server's owner chose for the launcher.

use std::collections::HashMap;

use async_trait::async_trait;
use sha2::{Digest, Sha256};
use uuid::Uuid;
use voltrs::Result;

use super::{Content, Scene};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LauncherServer {
    pub server_id: String,
    pub owner_id: String,
    /// Listed in the launcher, and open to its players only.
    pub enabled: bool,
    pub description: String,
    /// Players may add mods of their own.
    pub own_mods: bool,
    /// Players may add resource packs of their own.
    pub own_resource_packs: bool,
    /// Players may add shaders of their own.
    pub own_shaders: bool,
    /// The launcher's Play starts the server while it sleeps.
    pub starts: bool,
    /// Whether the server asked Mojang about its players before the launcher; `None` when that is not known.
    pub online_before: Option<bool>,
    /// The next start puts `online_before` back.
    pub restore: bool,
    /// Where players reached it last, for while its machine is off.
    pub address: Option<String>,
    /// The landscape players see; `None` shows the server's banner from the panel.
    pub scene: Option<Scene>,
}

impl LauncherServer {
    /// What open launchers compare to learn that they have to ask for the files again.
    pub fn build(&self, content: &Content) -> Uuid {
        let rules = [self.own_mods, self.own_resource_packs, self.own_shaders].map(u8::from);
        let digest = Sha256::new().chain_update(content.build).chain_update(rules).finalize();
        let mut id = [0; 16];
        id.copy_from_slice(&digest[..16]);
        uuid::Builder::from_custom_bytes(id).into_uuid()
    }
}

#[async_trait]
pub trait LauncherServerRepository: Send + Sync {
    async fn get(&self, server_id: &str) -> Result<Option<LauncherServer>>;
    async fn enabled(&self) -> Result<Vec<LauncherServer>>;
    async fn save(&self, server: &LauncherServer) -> Result<()>;
    /// Notes the last address known, and nothing the owner may be changing right now.
    async fn note_address(&self, server_id: &str, address: &str) -> Result<()>;
    /// The same for how the server checked accounts, and whether that has to be put back.
    async fn note_checks(&self, server_id: &str, online_before: Option<bool>, restore: bool) -> Result<()>;
    /// Mods the owner decided about, by key: whether the player may do without.
    async fn choices(&self, server_id: &str) -> Result<HashMap<String, bool>>;
    async fn choose(&self, server_id: &str, choices: &[(String, bool)]) -> Result<()>;
    async fn delete(&self, server_id: &str) -> Result<()>;
}
