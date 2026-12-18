//! What the plugins tab receives: Modrinth's answers and the installed jars, shaped for the page.

use voltrs::prelude::*;

use crate::plugins::application::{DependencyPreview, Installed, InstalledList};
use crate::plugins::domain::{CATEGORIES, ContentKind, Platform, Project, SORTS, SearchHit, Version};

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
    /// Modrinth's path segment of project pages: `plugin` or `mod`.
    pub project_type: String,
}

impl From<&Platform> for PlatformView {
    fn from(platform: &Platform) -> Self {
        let list = |items: &[&str]| items.iter().map(|item| (*item).to_owned()).collect();
        Self {
            kind: platform.kind(),
            software: platform.software.label().to_owned(),
            game_version: platform.game_version.clone(),
            folder: platform.kind().folder().to_owned(),
            loaders: list(platform.software.loaders()),
            categories: list(CATEGORIES),
            sorts: list(SORTS),
            project_type: platform.kind().project_type().to_owned(),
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
}

impl From<&Installed> for InstalledItem {
    fn from(item: &Installed) -> Self {
        Self {
            file_name: item.file_name.clone(),
            enabled: item.enabled,
            size: item.size,
            modified: item.modified,
            project: item.project.as_ref().map(ProjectSummary::from),
            version: item.version.as_ref().map(VersionSummary::from),
            update: item.update.as_ref().map(VersionSummary::from),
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
    pub fn new(list: &InstalledList, folder: &str) -> Self {
        Self {
            items: list.items.iter().map(InstalledItem::from).collect(),
            catalog_error: list.catalog_error.clone(),
            folder: folder.to_owned(),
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
    pub offset: u64,
    pub limit: u64,
}

/// One version in the install dialog.
#[model]
pub struct VersionDetail {
    pub summary: VersionSummary,
    pub changelog: String,
    /// Made for the server's game version.
    pub compatible: bool,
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
}

impl From<DependencyPreview> for DependencyView {
    fn from(preview: DependencyPreview) -> Self {
        Self {
            items: preview
                .items
                .iter()
                .map(|item| DependencyItem { project: ProjectSummary::from(&item.project), installed: item.installed })
                .collect(),
            manual: preview.manual,
            conflicts: preview.conflicts,
        }
    }
}
