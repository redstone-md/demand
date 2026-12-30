//! What the plugins tab receives: the catalog's answers and the installed files, shaped for the page.

use std::collections::HashMap;

use voltrs::prelude::*;

use crate::plugins::application::{DependencyInfo, DependencyPreview, Installed, InstalledList};
use crate::plugins::domain::{
    CATEGORIES, ContentKind, Platform, PluginSource, Project, SORTS, SearchHit, Software, UMOD_SORTS, Version,
};

/// What the server loads, for the page's filters and texts.
#[model]
pub struct PlatformView {
    pub kind: ContentKind,
    pub software: String,
    /// `None` when the server's configuration names no exact version.
    pub game_version: Option<String>,
    pub folder: String,
    pub loaders: Vec<String>,
    pub categories: Vec<String>,
    pub sorts: Vec<String>,
    /// The address of a project's page is this and the project's slug.
    pub project_url: String,
    /// The catalog's name.
    pub catalog: String,
    /// The ending of a plugin's file, such as `.jar`.
    pub extension: String,
    /// Rust: plugins load while the game runs, and have settings and permissions here.
    pub live: bool,
}

impl From<&Platform> for PlatformView {
    fn from(platform: &Platform) -> Self {
        let list = |items: &[&str]| items.iter().map(|item| (*item).to_owned()).collect();
        let software = platform.software;
        let rust = software.is_rust();
        Self {
            kind: platform.kind(),
            software: software.label().to_owned(),
            game_version: platform.game_version.clone(),
            folder: software.folder().to_owned(),
            loaders: list(software.loaders()),
            categories: if rust { Vec::new() } else { list(CATEGORIES) },
            sorts: list(if rust { UMOD_SORTS } else { SORTS }),
            project_url: match rust {
                true => "https://umod.org/plugins/".into(),
                false => format!("https://modrinth.com/{}/", platform.kind().project_type()),
            },
            catalog: if rust { "uMod" } else { "Modrinth" }.into(),
            extension: software.extension().to_owned(),
            live: rust,
        }
    }
}

/// Only the categories the page knows; Modrinth lists loaders among them.
fn known(categories: &[String]) -> Vec<String> {
    categories.iter().filter(|category| CATEGORIES.contains(&category.as_str())).cloned().collect()
}

#[model]
pub struct ProjectSummary {
    pub id: String,
    pub slug: String,
    pub title: String,
    pub description: String,
    pub icon_url: Option<String>,
    pub categories: Vec<String>,
    pub color: Option<u32>,
}

impl From<&Project> for ProjectSummary {
    fn from(project: &Project) -> Self {
        Self {
            id: project.id.clone(),
            slug: project.slug.clone().unwrap_or_else(|| project.id.clone()),
            title: project.title.clone(),
            description: project.description.clone(),
            icon_url: project.icon_url.clone().filter(|url| !url.is_empty()),
            categories: known(&project.categories),
            color: project.color,
        }
    }
}

#[model]
pub struct VersionSummary {
    pub id: String,
    pub number: String,
    pub name: String,
    /// release, beta or alpha.
    pub version_type: String,
    pub game_versions: Vec<String>,
    pub loaders: Vec<String>,
    /// ISO 8601.
    pub published: String,
    pub downloads: u64,
}

impl From<&Version> for VersionSummary {
    fn from(version: &Version) -> Self {
        Self {
            id: version.id.clone(),
            number: version.version_number.clone(),
            name: version.name.clone(),
            version_type: version.version_type.clone(),
            game_versions: version.game_versions.clone(),
            loaders: version.loaders.clone(),
            published: version.date_published.clone(),
            downloads: version.downloads,
        }
    }
}

/// What the source of a Rust plugin tells.
#[model]
pub struct SourceView {
    pub title: String,
    pub author: String,
    pub requires: Vec<String>,
    pub permissions: Vec<String>,
}

impl From<&PluginSource> for SourceView {
    fn from(source: &PluginSource) -> Self {
        Self {
            title: source.title.clone(),
            author: source.author.clone(),
            requires: source.requires.clone(),
            permissions: source.permissions.clone(),
        }
    }
}

#[model]
pub struct InstalledItem {
    pub file_name: String,
    pub enabled: bool,
    pub size: u64,
    /// Unix seconds of the file's last change.
    pub modified: u64,
    pub project: Option<ProjectSummary>,
    pub version: Option<VersionSummary>,
    pub update: Option<VersionSummary>,
    pub source: Option<SourceView>,
    /// Why the running game did not load it, as the game said it.
    pub problem: Option<String>,
}

impl InstalledItem {
    fn new(item: &Installed, problem: Option<String>) -> Self {
        Self {
            file_name: item.file_name.clone(),
            enabled: item.enabled,
            size: item.size,
            modified: item.modified,
            project: item.project.as_ref().map(ProjectSummary::from),
            version: item.version.as_ref().map(VersionSummary::from),
            update: item.update.as_ref().map(VersionSummary::from),
            source: item.source.as_deref().map(SourceView::from),
            problem,
        }
    }
}

#[model]
pub struct InstalledView {
    pub items: Vec<InstalledItem>,
    /// Shown as a small warning: the files are listed without their catalog details.
    pub catalog_error: Option<String>,
    pub folder: String,
}

impl InstalledView {
    /// `problems` are what the game said about its plugins, by class name.
    pub fn new(list: &InstalledList, software: Software, problems: &HashMap<String, String>) -> Self {
        let problem =
            |item: &Installed| problems.get(software.stem(&item.file_name)?).filter(|_| item.enabled).cloned();
        Self {
            items: list.items.iter().map(|item| InstalledItem::new(item, problem(item))).collect(),
            catalog_error: list.catalog_error.clone(),
            folder: software.folder().to_owned(),
        }
    }
}

#[model]
pub struct CatalogHit {
    pub project_id: String,
    pub slug: String,
    pub title: String,
    pub description: String,
    pub author: String,
    pub icon_url: Option<String>,
    pub downloads: u64,
    pub follows: u64,
    pub categories: Vec<String>,
    pub game_versions: Vec<String>,
    /// ISO 8601.
    pub updated: Option<String>,
    /// Modrinth marks it as unsupported on servers.
    pub client_only: bool,
    /// Made for the server's game version, or the version is unknown.
    pub compatible: bool,
    pub color: Option<u32>,
}

impl CatalogHit {
    pub fn new(hit: SearchHit, platform: &Platform) -> Self {
        let mut categories = known(&hit.display_categories);
        if categories.is_empty() {
            categories = known(&hit.categories);
        }
        Self {
            compatible: platform.fits(&hit.versions),
            client_only: hit.server_side == "unsupported",
            slug: hit.slug.unwrap_or_else(|| hit.project_id.clone()),
            project_id: hit.project_id,
            title: hit.title,
            description: hit.description,
            author: hit.author,
            icon_url: hit.icon_url.filter(|url| !url.is_empty()),
            downloads: hit.downloads,
            follows: hit.follows,
            categories,
            game_versions: hit.versions,
            updated: hit.date_modified,
            color: hit.color,
        }
    }
}

#[model]
pub struct CatalogResults {
    pub hits: Vec<CatalogHit>,
    pub total: u64,
}

/// One version in the install dialog.
#[model]
pub struct VersionDetail {
    pub summary: VersionSummary,
    pub changelog: String,
    /// Made for the server's game version.
    pub compatible: bool,
}

impl VersionDetail {
    pub fn new(version: &Version, compatible: bool) -> Self {
        let changelog = version.changelog.clone().unwrap_or_default();
        Self { summary: VersionSummary::from(version), changelog, compatible }
    }
}

#[model]
pub struct ProjectVersions {
    pub project: ProjectSummary,
    pub versions: Vec<VersionDetail>,
    /// The version selected when the dialog opens.
    pub selected: Option<String>,
}

#[model]
pub struct DependencyItem {
    pub project: ProjectSummary,
    pub installed: bool,
}

#[model]
pub struct DependencyView {
    pub items: Vec<DependencyItem>,
    pub manual: Vec<String>,
    pub conflicts: Vec<String>,
    /// Plugins this one works together with; it runs without them.
    pub works_with: Vec<DependencyItem>,
}

impl From<DependencyPreview> for DependencyView {
    fn from(preview: DependencyPreview) -> Self {
        let item = |item: &DependencyInfo| DependencyItem {
            project: ProjectSummary::from(&item.project),
            installed: item.installed,
        };
        Self {
            items: preview.items.iter().map(item).collect(),
            works_with: preview.works_with.iter().map(item).collect(),
            manual: preview.manual,
            conflicts: preview.conflicts,
        }
    }
}
