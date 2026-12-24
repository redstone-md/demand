//! Modpacks: where they come from, what a version of one needs, and the pack a server is made from.

mod aside;
mod catalogue;
mod client;
mod compose;
mod engine;
mod ftb;
mod library;
mod loader;
mod manifest;
mod memory;
mod mrpack;
mod plan;
mod technic;

use async_trait::async_trait;
use voltrs::prelude::*;

pub use aside::set_aside;
pub use catalogue::{
    CATEGORIES, Category, PackCard, PackDetails, PackPreview, PackQuery, PackSort, PackVersion, Picture, Slice,
    sort_versions,
};
pub use client::{ClientFile, ClientPack, MissingFile, Origin};
pub use compose::{IndexFile, Needs, PACK_PATHS, PACK_SHELVES, write_index};
pub use engine::Engine;
pub use ftb::{FtbListing, FtbPack, FtbProject, FtbVersion, UNKNOWN as FTB_UNKNOWN};
pub use library::{LibraryRepository, MAX_SAVED, MAX_SAVED_BYTES, SavedPack};
pub use loader::{Loader, Runtime, java_for};
pub use manifest::{Manifest, mods_in, server_root};
pub use mrpack::{About, INDEX, Side, read_about, read_index};
pub use plan::{Blocked, Plan, PlanFile, RemoteFile, download_allowed};
pub use technic::{Picture as TechnicPicture, TECHNIC_ARCHIVE, TECHNIC_EGG, TechnicPack};

/// A catalogue of modpacks.
#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum PackSource {
    Modrinth,
    Curseforge,
    Ftb,
    Technic,
    /// An `.mrpack` somebody uploaded. Its project and its version are both the SHA-512 of the file.
    File,
}

impl PackSource {
    /// Those that can be searched.
    pub const CATALOGUES: [Self; 4] = [Self::Modrinth, Self::Curseforge, Self::Ftb, Self::Technic];
    const ALL: [Self; 5] = [Self::Modrinth, Self::Curseforge, Self::Ftb, Self::Technic, Self::File];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Modrinth => "modrinth",
            Self::Curseforge => "curseforge",
            Self::Ftb => "ftb",
            Self::Technic => "technic",
            Self::File => "file",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|source| source.as_str() == value)
    }
}

/// The pack a server runs. Of a CurseForge pack only what the server needs is kept, as its API terms ask.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServerPack {
    pub server_id: String,
    pub source: PackSource,
    pub project: String,
    pub version: String,
    pub title: String,
    pub version_name: String,
    pub runtime: Runtime,
    /// The machine this version was installed on; its later starts need no list of files.
    pub installed_on: Option<String>,
}

impl ServerPack {
    /// The loader Demand installs; `None` when the pack's archive brings its own.
    pub fn loader(&self) -> Option<Loader> {
        (self.source != PackSource::Technic).then_some(self.runtime.loader)
    }

    /// The id an agent compares with what it installed.
    pub fn id(&self) -> String {
        match self.source {
            PackSource::File => format!("{}:{}", self.source.as_str(), self.version),
            _ => format!("{}:{}:{}", self.source.as_str(), self.project, self.version),
        }
    }
}

#[async_trait]
pub trait PackRepository: Send + Sync {
    async fn get(&self, server_id: &str) -> Result<Option<ServerPack>>;
    /// Stores the pack of its server in place of the one before.
    async fn save(&self, pack: &ServerPack) -> Result<()>;
    /// Notes where `version` is installed; a server that has moved on to another version is left alone.
    async fn mark_installed(&self, server_id: &str, version: &str, machine_id: Option<&str>) -> Result<()>;
    async fn delete(&self, server_id: &str) -> Result<()>;
    /// The uploaded files servers are made from, by their SHA-512.
    async fn uploads(&self) -> Result<Vec<String>>;
}
