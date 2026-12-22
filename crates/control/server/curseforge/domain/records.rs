//! CurseForge's records as its API sends them; fields Demand does not use are left out.

use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Mod {
    pub id: u32,
    pub name: String,
    #[serde(default)]
    pub slug: String,
    #[serde(default)]
    pub links: Links,
    #[serde(default)]
    pub summary: String,
    /// The API sends it as a floating point number.
    #[serde(default)]
    pub download_count: f64,
    #[serde(default)]
    pub thumbs_up_count: u64,
    pub class_id: Option<u32>,
    #[serde(default)]
    pub categories: Vec<Category>,
    #[serde(default)]
    pub authors: Vec<Author>,
    pub logo: Option<Image>,
    #[serde(default)]
    pub screenshots: Vec<Image>,
    #[serde(default)]
    pub main_file_id: u32,
    #[serde(default)]
    pub latest_files_indexes: Vec<FileIndex>,
    /// ISO 8601.
    #[serde(default)]
    pub date_modified: String,
    #[serde(default)]
    pub date_released: String,
    /// `Some(false)` when the author lets only CurseForge's own app download the files.
    pub allow_mod_distribution: Option<bool>,
}

impl Mod {
    /// Whether other programs may download its files; the API leaves the field out for "yes".
    pub fn distributable(&self) -> bool {
        self.allow_mod_distribution != Some(false)
    }

    /// Its page on CurseForge.
    pub fn page(&self) -> Option<&str> {
        self.links.website_url.as_deref().filter(|url| url.starts_with("https://"))
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Links {
    pub website_url: Option<String>,
    pub source_url: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Author {
    pub name: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Image {
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub thumbnail_url: String,
    #[serde(default)]
    pub url: String,
}

/// The newest files by game version and loader.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileIndex {
    pub game_version: String,
    pub file_id: u32,
    pub mod_loader: Option<u32>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Category {
    pub id: u32,
    pub name: String,
    #[serde(default)]
    pub slug: String,
    pub icon_url: Option<String>,
    pub class_id: Option<u32>,
    pub parent_category_id: Option<u32>,
    pub is_class: Option<bool>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct File {
    pub id: u32,
    pub mod_id: u32,
    #[serde(default)]
    pub display_name: String,
    pub file_name: String,
    /// 1 release, 2 beta, 3 alpha.
    #[serde(default)]
    pub release_type: u32,
    #[serde(default)]
    pub hashes: Vec<FileHash>,
    /// ISO 8601.
    #[serde(default)]
    pub file_date: String,
    #[serde(default)]
    pub file_length: u64,
    #[serde(default)]
    pub download_count: u64,
    /// `None` when the author forbids downloads by other programs. Never built by hand in that case.
    pub download_url: Option<String>,
    /// Game versions, loaders and sides mixed, such as `1.20.1`, `Forge`, `Server`.
    #[serde(default)]
    pub game_versions: Vec<String>,
    pub is_server_pack: Option<bool>,
    /// The file for servers the author published with this one.
    pub server_pack_file_id: Option<u32>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameVersion {
    pub version_string: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct FileHash {
    pub value: String,
    /// 1 SHA-1, 2 MD5.
    pub algo: u32,
}

impl File {
    pub fn sha1(&self) -> Option<&str> {
        self.hashes.iter().find(|hash| hash.algo == 1).map(|hash| hash.value.as_str())
    }

    pub fn url(&self) -> Option<&str> {
        self.download_url.as_deref().filter(|url| !url.is_empty())
    }

    pub fn server_pack(&self) -> Option<u32> {
        self.server_pack_file_id.filter(|id| *id != 0)
    }

    /// `release`, `beta` or `alpha`.
    pub fn channel(&self) -> &'static str {
        match self.release_type {
            2 => "beta",
            3 => "alpha",
            _ => "release",
        }
    }

    /// The Minecraft versions among `game_versions`.
    pub fn minecraft_versions(&self) -> impl Iterator<Item = &str> {
        self.game_versions.iter().map(String::as_str).filter(|tag| tag.starts_with(|c: char| c.is_ascii_digit()))
    }
}

#[derive(Clone, Copy, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Pagination {
    pub index: u32,
    pub page_size: u32,
    pub result_count: u32,
    pub total_count: u32,
}
