//! The parts of CurseForge's API Demand reads (<https://docs.curseforge.com>), and what a search can ask for.

mod records;

use voltrs::prelude::*;

pub use records::{Category, File, GameVersion, Image, Mod, Pagination};

/// Minecraft Java.
pub const GAME_ID: u32 = 432;
/// The API answers at most this many items a page.
pub const MAX_PAGE_SIZE: u32 = 50;
/// The API refuses pages that end past this item.
pub const MAX_RESULTS: u32 = 10_000;

/// CurseForge's sections of the Minecraft catalogue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    Mods,
    ResourcePacks,
    Shaders,
    Worlds,
    Modpacks,
}

impl Class {
    pub fn id(self) -> u32 {
        match self {
            Self::Mods => 6,
            Self::ResourcePacks => 12,
            Self::Shaders => 6552,
            Self::Worlds => 17,
            Self::Modpacks => 4471,
        }
    }

    /// The folder of the game its files go to; `None` for what is no single file there.
    pub fn folder(self) -> Option<&'static str> {
        match self {
            Self::Mods => Some("mods"),
            Self::ResourcePacks => Some("resourcepacks"),
            Self::Shaders => Some("shaderpacks"),
            Self::Worlds | Self::Modpacks => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModLoader {
    Forge,
    Fabric,
    Quilt,
    NeoForge,
}

impl ModLoader {
    pub fn id(self) -> u32 {
        match self {
            Self::Forge => 1,
            Self::Fabric => 4,
            Self::Quilt => 5,
            Self::NeoForge => 6,
        }
    }
}

/// Orders of a search, each with its natural direction.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sort {
    #[default]
    Popularity,
    Downloads,
    Updated,
    Newest,
    Name,
    Rating,
}

impl Sort {
    /// `sortField` and `sortOrder`.
    pub fn field(self) -> (u32, &'static str) {
        match self {
            Self::Popularity => (2, "desc"),
            Self::Downloads => (6, "desc"),
            Self::Updated => (3, "desc"),
            Self::Newest => (11, "desc"),
            Self::Name => (4, "asc"),
            Self::Rating => (12, "desc"),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Search {
    pub class: Class,
    pub query: String,
    pub category: Option<u32>,
    pub game_version: Option<String>,
    pub loader: Option<ModLoader>,
    pub sort: Sort,
    pub offset: u32,
    pub limit: u32,
}

/// Where the instance's key comes from.
#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum KeySource {
    None,
    /// `CURSEFORGE_API_KEY`; it wins over a stored one and is changed only there.
    Environment,
    Stored,
    /// Compiled into official builds; either of the others wins over it.
    BuiltIn,
}
