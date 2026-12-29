//! The parts of uMod's answers this feature reads, turned into the catalog's own records.

use serde::Deserialize;

use super::catalog::{FileHashes, Project, SearchHit, Version, VersionFile};

/// Sort orders of uMod's search, by the names the page uses. It knows no relevance, so downloads come first.
pub const UMOD_SORTS: &[&str] = &["downloads", "updated", "newest"];
const RUST: &str = "rust";
/// Games that uMod lists as this one run in all of them.
const UNIVERSAL: &str = "universal";

#[derive(Clone, Debug, Deserialize)]
pub struct UmodPage {
    pub data: Vec<UmodPlugin>,
    #[serde(default)]
    pub total: u64,
}

/// One plugin. uMod publishes only its newest version.
#[derive(Clone, Debug, Deserialize)]
pub struct UmodPlugin {
    /// The class name, which is also the file's name: `Kits`.
    pub name: String,
    pub title: String,
    pub slug: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub author: Option<String>,
    pub icon_url: Option<String>,
    #[serde(default)]
    pub downloads: u64,
    #[serde(default)]
    pub latest_release_version: Option<String>,
    /// SHA-1 of the newest file.
    #[serde(default)]
    pub latest_release_version_checksum: Option<String>,
    #[serde(default)]
    pub latest_release_at_atom: Option<String>,
    #[serde(default)]
    games_detail: Vec<UmodGame>,
}

#[derive(Clone, Debug, Deserialize)]
struct UmodGame {
    slug: String,
}

impl UmodPlugin {
    pub fn for_rust(&self) -> bool {
        self.games_detail.iter().any(|game| game.slug == RUST || game.slug == UNIVERSAL)
    }

    pub fn file_name(&self) -> String {
        format!("{}.cs", self.name)
    }

    /// Whether a file whose head names `author` is this plugin and not another one of the same name. Authors take
    /// turns, so one of the names is enough.
    pub fn is_by(&self, author: &str) -> bool {
        let names = |text: &str| -> Vec<String> {
            let lower = text.to_lowercase();
            let split = lower.split([',', '/', '&', ' ']);
            split.filter(|name| name.len() > 1).map(str::to_owned).collect()
        };
        let own = names(self.author.as_deref().unwrap_or_default());
        names(author).iter().any(|name| own.contains(name))
    }

    pub fn project(&self) -> Project {
        Project {
            id: self.name.clone(),
            slug: Some(self.slug.clone()),
            title: self.title.clone(),
            description: self.description.clone().unwrap_or_default(),
            icon_url: self.icon_url.clone(),
            categories: Vec::new(),
            server_side: "required".into(),
            client_side: "unsupported".into(),
            color: None,
        }
    }

    /// The newest version, the only one there is to install.
    pub fn version(&self) -> Version {
        let number = self.latest_release_version.clone().unwrap_or_default();
        Version {
            id: format!("{}@{number}", self.name),
            project_id: self.name.clone(),
            name: String::new(),
            version_number: number,
            changelog: None,
            dependencies: Vec::new(),
            game_versions: Vec::new(),
            version_type: "release".into(),
            loaders: vec!["oxide".into()],
            date_published: self.latest_release_at_atom.clone().unwrap_or_default(),
            downloads: self.downloads,
            files: vec![VersionFile {
                hashes: FileHashes { sha512: None, sha1: self.latest_release_version_checksum.clone() },
                url: String::new(),
                filename: self.file_name(),
                primary: true,
                size: 0,
            }],
        }
    }

    pub fn hit(self) -> SearchHit {
        SearchHit {
            project_id: self.name,
            slug: Some(self.slug),
            title: self.title,
            description: self.description.unwrap_or_default(),
            author: self.author.unwrap_or_default(),
            icon_url: self.icon_url,
            downloads: self.downloads,
            follows: 0,
            categories: Vec::new(),
            display_categories: Vec::new(),
            versions: Vec::new(),
            date_modified: self.latest_release_at_atom,
            server_side: "required".into(),
            color: None,
            featured_gallery: None,
            gallery: Vec::new(),
        }
    }
}

/// Whether version `latest` is above `own`, comparing their numbers from left to right.
pub fn newer(latest: &str, own: &str) -> bool {
    let numbers = |version: &str| -> Vec<u64> {
        let mut parts: Vec<u64> = version
            .trim_start_matches(['v', 'V'])
            .split(|c: char| !c.is_ascii_digit())
            .filter_map(|part| part.parse().ok())
            .collect();
        while parts.last() == Some(&0) {
            parts.pop();
        }
        parts
    };
    numbers(latest) > numbers(own)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_compare_by_number_and_plugins_by_author() {
        assert!(newer("1.10.0", "1.9.6"));
        assert!(!newer("2.0", "2.0.0"));
        assert!(!newer("1.0.0", "1.2"));
        let json = r#"{"name":"BuildingGrades","title":"Building Grades","slug":"building-grades","icon_url":null,
            "author":"Arainrr","games_detail":[{"slug":"rust"}]}"#;
        let plugin: UmodPlugin = serde_json::from_str(json).unwrap();
        assert!(plugin.for_rust());
        assert!(plugin.is_by("Default/Arainrr"));
        assert!(!plugin.is_by("SomeoneElse"));
    }
}
