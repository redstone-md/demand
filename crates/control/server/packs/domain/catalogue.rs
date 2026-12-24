//! Packs as the catalogue shows them, whichever source they come from.

use voltrs::prelude::*;

use super::{Blocked, Loader, PackSource};

/// What a search can ask for.
#[derive(Clone, Debug, Default)]
pub struct PackQuery {
    pub text: String,
    pub category: Option<Category>,
    pub loader: Option<Loader>,
    pub game_version: Option<String>,
    pub sort: PackSort,
    pub page: u32,
}

impl PackQuery {
    /// Whether it asks for more than a name.
    pub fn filtered(&self) -> bool {
        self.category.is_some() || self.loader.is_some() || self.game_version.is_some()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PackSort {
    #[default]
    Popular,
    Downloads,
    Updated,
    Newest,
}

impl PackSort {
    pub fn parse(value: &str) -> Option<Self> {
        Some(match value {
            "popular" => Self::Popular,
            "downloads" => Self::Downloads,
            "updated" => Self::Updated,
            "newest" => Self::Newest,
            _ => return None,
        })
    }
}

/// A category with its name at each source; one source may not have it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Category {
    pub id: &'static str,
    pub modrinth: Option<&'static str>,
    pub curseforge: Option<u32>,
    /// Its tag at Feed The Beast.
    pub ftb: Option<&'static str>,
}

const fn category(
    id: &'static str,
    modrinth: Option<&'static str>,
    curseforge: Option<u32>,
    ftb: Option<&'static str>,
) -> Category {
    Category { id, modrinth, curseforge, ftb }
}

/// CurseForge's ids are its own and never change.
pub const CATEGORIES: &[Category] = &[
    category("adventure", Some("adventure"), Some(4475), Some("Adventure")),
    category("technology", Some("technology"), Some(4472), Some("Tech")),
    category("magic", Some("magic"), Some(4473), Some("Magic")),
    category("quests", Some("quests"), Some(4478), Some("Questing")),
    category("combat", Some("combat"), Some(4483), Some("Combat")),
    category("challenging", Some("challenging"), Some(4479), Some("Challenge")),
    category("multiplayer", Some("multiplayer"), Some(4484), None),
    category("lightweight", Some("lightweight"), Some(4481), Some("Light")),
    category("optimization", Some("optimization"), None, None),
    category("kitchen-sink", Some("kitchen-sink"), Some(4482), Some("Kitchen Sink")),
    category("skyblock", None, Some(4736), Some("Skyblock")),
    category("exploration", None, Some(4476), Some("Exploration")),
    category("horror", None, Some(7418), None),
    category("vanilla", None, Some(5128), None),
];

impl Category {
    pub fn known_at(&self, source: PackSource) -> bool {
        match source {
            PackSource::Modrinth => self.modrinth.is_some(),
            PackSource::Curseforge => self.curseforge.is_some(),
            PackSource::Ftb => self.ftb.is_some(),
            PackSource::Technic | PackSource::File => false,
        }
    }

    pub fn find(id: &str) -> Option<Self> {
        CATEGORIES.iter().copied().find(|category| category.id == id)
    }
}

#[model]
#[derive(Clone, Debug)]
pub struct PackCard {
    pub source: PackSource,
    pub id: String,
    pub title: String,
    pub summary: String,
    pub author: String,
    pub icon: Option<String>,
    /// A picture of the game with the pack.
    pub art: Option<String>,
    pub downloads: u64,
    /// ISO 8601.
    pub updated: String,
    pub loaders: Vec<Loader>,
    /// Newest first.
    pub game_versions: Vec<String>,
    /// Its page at the source.
    pub url: String,
    /// False when the author lets only the source's own app download it.
    pub installable: bool,
}

#[model]
#[derive(Clone, Debug)]
pub struct Picture {
    pub url: String,
    pub title: String,
}

#[model]
#[derive(Clone, Debug)]
pub struct PackDetails {
    pub card: PackCard,
    /// Cleaned HTML.
    pub body: String,
    pub gallery: Vec<Picture>,
}

#[model]
#[derive(Clone, Debug)]
pub struct PackVersion {
    pub id: String,
    pub name: String,
    pub game_versions: Vec<String>,
    pub loaders: Vec<Loader>,
    /// `release`, `beta` or `alpha`.
    pub channel: String,
    /// ISO 8601.
    pub published: String,
    pub downloads: u64,
    /// Bytes of the pack's own file.
    pub size: u64,
}

/// One page of a list; `more` when another one follows.
#[derive(Clone, Debug)]
pub struct Slice<T> {
    pub items: Vec<T>,
    pub more: bool,
}

/// What creating a server from a version means, shown before it is done.
#[model]
#[derive(Clone, Debug)]
pub struct PackPreview {
    pub version: String,
    /// `None` when the pack's archive brings its own.
    pub loader: Option<Loader>,
    pub loader_version: String,
    pub game_version: String,
    pub java: u32,
    /// `None` when only the installed pack tells.
    pub mods: Option<u32>,
    /// Bytes to download on the machine.
    pub size: Option<u64>,
    pub memory_mb: u32,
    /// The author published files for servers.
    pub server_pack: bool,
    /// Mods left out because they run only in the player's game.
    pub left_out: Vec<String>,
    /// Mods only the source's own app may download; with any, the pack cannot be installed.
    pub blocked: Vec<Blocked>,
}

/// Newest first, by number: `1.20.1` before `1.9`, and versions named after a year before both.
pub fn sort_versions(versions: &mut Vec<String>) {
    let key = |version: &str| version.split('.').map(|part| part.parse().unwrap_or(0)).collect::<Vec<u32>>();
    versions.retain(|version| version.starts_with(|first: char| first.is_ascii_digit()) && !version.contains('-'));
    versions.sort_by_key(|version| std::cmp::Reverse(key(version)));
    versions.dedup();
}
