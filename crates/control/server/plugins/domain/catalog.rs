//! The parts of Modrinth's API v2 this feature reads, and the rules that pick versions and files.

use serde::Deserialize;

use super::software::Platform;

/// Categories the catalog offers as filters; Modrinth mixes loader names into `categories`, which are
/// hidden by keeping only these.
pub const CATEGORIES: &[&str] = &[
    "management",
    "economy",
    "worldgen",
    "utility",
    "optimization",
    "social",
    "game-mechanics",
    "adventure",
    "technology",
    "minigame",
    "library",
];

/// Sort orders of `/search`.
pub const SORTS: &[&str] = &["relevance", "downloads", "follows", "newest", "updated"];

#[derive(Clone, Debug, Deserialize)]
pub struct SearchPage {
    pub hits: Vec<SearchHit>,
    pub offset: u64,
    pub limit: u64,
    pub total_hits: u64,
}

#[derive(Clone, Debug, Deserialize)]
pub struct SearchHit {
    pub project_id: String,
    pub slug: Option<String>,
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub author: String,
    pub icon_url: Option<String>,
    #[serde(default)]
    pub downloads: u64,
    #[serde(default)]
    pub follows: u64,
    #[serde(default)]
    pub categories: Vec<String>,
    #[serde(default)]
    pub display_categories: Vec<String>,
    /// Game versions.
    #[serde(default)]
    pub versions: Vec<String>,
    pub date_modified: Option<String>,
    #[serde(default)]
    pub server_side: String,
    pub color: Option<u32>,
    pub featured_gallery: Option<String>,
    #[serde(default)]
    pub gallery: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Project {
    pub id: String,
    pub slug: Option<String>,
    pub title: String,
    #[serde(default)]
    pub description: String,
    pub icon_url: Option<String>,
    #[serde(default)]
    pub categories: Vec<String>,
    #[serde(default)]
    pub server_side: String,
    #[serde(default)]
    pub client_side: String,
    pub color: Option<u32>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Version {
    pub id: String,
    pub project_id: String,
    #[serde(default)]
    pub name: String,
    pub version_number: String,
    pub changelog: Option<String>,
    #[serde(default)]
    pub dependencies: Vec<Dependency>,
    #[serde(default)]
    pub game_versions: Vec<String>,
    #[serde(default)]
    pub version_type: String,
    #[serde(default)]
    pub loaders: Vec<String>,
    pub date_published: String,
    #[serde(default)]
    pub downloads: u64,
    #[serde(default)]
    pub files: Vec<VersionFile>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Dependency {
    pub version_id: Option<String>,
    pub project_id: Option<String>,
    pub file_name: Option<String>,
    pub dependency_type: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct VersionFile {
    pub hashes: FileHashes,
    pub url: String,
    pub filename: String,
    #[serde(default)]
    pub primary: bool,
    #[serde(default)]
    pub size: u64,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct FileHashes {
    pub sha512: Option<String>,
    pub sha1: Option<String>,
}

impl Version {
    /// The file to install: the primary one, else the first.
    pub fn primary_file(&self) -> Option<&VersionFile> {
        self.files.iter().find(|file| file.primary).or_else(|| self.files.first())
    }

    /// Dependencies that must be installed with this version.
    pub fn required(&self) -> impl Iterator<Item = &Dependency> {
        self.dependencies.iter().filter(|dependency| dependency.dependency_type == "required")
    }
}

/// The version an install picks when none is named, from a newest-first list: `preferred` if listed,
/// else the newest made for the server's game version, else the newest.
pub fn default_version<'a>(
    versions: &'a [Version],
    preferred: Option<&str>,
    platform: &Platform,
) -> Option<&'a Version> {
    preferred
        .and_then(|id| versions.iter().find(|version| version.id == id))
        .or_else(|| {
            platform.game_version.as_ref()?;
            versions.iter().find(|version| platform.fits(&version.game_versions))
        })
        .or_else(|| versions.first())
}

/// Whether `latest` replaces `installed`: another version, published later, so a re-upload is not an update.
pub fn is_update(installed: &Version, latest: &Version) -> bool {
    latest.id != installed.id && latest.date_published > installed.date_published
}

/// A file name as one path segment, so a catalog entry cannot place a file outside the content folder.
pub fn safe_file_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 255
        && !name.contains(['/', '\\', '\0'])
        && !name.contains("..")
        && !name.starts_with('.')
}

/// The `facets` parameter of `/search`: inner arrays are OR, the outer array AND.
pub fn search_facets(platform: &Platform, category: Option<&str>, include_incompatible: bool) -> String {
    let kind = platform.kind();
    let mut facets: Vec<Vec<String>> = vec![vec![format!("project_type:{}", kind.project_type())]];
    // Hides client-only projects, for plugins and mods alike.
    facets.push(vec!["server_side:required".into(), "server_side:optional".into()]);
    facets.push(platform.software.loaders().iter().map(|loader| format!("categories:{loader}")).collect());
    if let Some(category) = category {
        facets.push(vec![format!("categories:{category}")]);
    }
    if let (Some(version), false) = (&platform.game_version, include_incompatible) {
        facets.push(vec![format!("versions:{version}")]);
    }
    serde_json::to_string(&facets).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::domain::Software;

    fn version(id: &str, games: &[&str], published: &str) -> Version {
        Version {
            id: id.into(),
            project_id: "p".into(),
            name: String::new(),
            version_number: id.into(),
            changelog: None,
            dependencies: Vec::new(),
            game_versions: games.iter().map(|game| (*game).to_owned()).collect(),
            version_type: "release".into(),
            loaders: vec!["paper".into()],
            date_published: published.into(),
            downloads: 0,
            files: Vec::new(),
        }
    }

    #[test]
    fn default_version_prefers_the_named_then_the_compatible_then_the_newest() {
        let versions = [
            version("c", &["1.21.5"], "2025-03"),
            version("b", &["1.21.4"], "2025-02"),
            version("a", &["1.20"], "2025-01"),
        ];
        let known = Platform { software: Software::Paper, game_version: Some("1.21.4".into()) };
        assert_eq!(default_version(&versions, Some("a"), &known).unwrap().id, "a");
        assert_eq!(default_version(&versions, Some("gone"), &known).unwrap().id, "b");
        let unknown = Platform { software: Software::Paper, game_version: None };
        assert_eq!(default_version(&versions, None, &unknown).unwrap().id, "c");
        assert!(is_update(&versions[1], &versions[0]) && !is_update(&versions[0], &versions[1]));
    }

    #[test]
    fn facets_filter_by_loader_category_and_game_version() {
        let paper = Platform { software: Software::Paper, game_version: Some("1.21.4".into()) };
        let facets = search_facets(&paper, Some("economy"), false);
        assert_eq!(
            facets,
            r#"[["project_type:plugin"],["server_side:required","server_side:optional"],["categories:paper","categories:spigot","categories:bukkit"],["categories:economy"],["versions:1.21.4"]]"#
        );
        assert!(!search_facets(&paper, None, true).contains("versions:"));
        for name in ["../x.jar", "a/b.jar", ".hidden.jar", ""] {
            assert!(!safe_file_name(name), "{name:?} was accepted");
        }
    }
}
