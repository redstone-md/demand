//! Packs people keep: those they uploaded and those they made of a server.

use async_trait::async_trait;
use voltrs::Result;

use super::{Loader, PackCard, PackSource};

/// Packs one account may keep.
pub const MAX_SAVED: usize = 50;
/// What all packs of one account may take on this instance's disk.
pub const MAX_SAVED_BYTES: u64 = 10 << 30;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedPack {
    pub owner_id: String,
    /// Names the file, and the pack: a source `file` has it as project and as version.
    pub sha512: String,
    pub title: String,
    pub version_name: String,
    pub summary: String,
    pub loader: Loader,
    pub game_version: String,
    pub size: u64,
    /// The server it was made of; `None` for an upload.
    pub server_name: Option<String>,
    /// Unix seconds.
    pub created_at: i64,
}

impl SavedPack {
    /// As the catalogue shows it. `updated` is ISO 8601.
    pub fn card(self, updated: String) -> PackCard {
        PackCard {
            source: PackSource::File,
            id: self.sha512,
            title: format!("{} {}", self.title, self.version_name).trim_end().to_owned(),
            summary: self.summary,
            author: self.server_name.unwrap_or_default(),
            icon: None,
            art: None,
            downloads: 0,
            updated,
            loaders: vec![self.loader],
            game_versions: vec![self.game_version],
            url: String::new(),
            installable: true,
        }
    }
}

#[async_trait]
pub trait LibraryRepository: Send + Sync {
    /// The packs of an account, newest first.
    async fn list(&self, owner_id: &str) -> Result<Vec<SavedPack>>;
    /// Stores the pack in place of an equal file the account has.
    async fn save(&self, pack: &SavedPack) -> Result<()>;
    async fn delete(&self, owner_id: &str, sha512: &str) -> Result<()>;
    async fn forget_owner(&self, owner_id: &str) -> Result<()>;
    /// The files anybody keeps, by their SHA-512.
    async fn files(&self) -> Result<Vec<String>>;
}
