//! Catalog actions: search, the versions of a project, and what a version needs.

use voltrs::prelude::*;

use super::page::target_of;
use super::views::{CatalogHit, CatalogResults, DependencyView, ProjectSummary, ProjectVersions, VersionDetail};
use crate::auth::presentation::guards::signed_in;
use crate::machines::Machines;
use crate::plugins::Plugins;
use crate::plugins::application::page;
use crate::plugins::domain::{CATEGORIES, SORTS, default_version, search_facets};

/// Cards per page; Modrinth allows up to 100.
const PAGE_SIZE: u64 = 12;
/// Modrinth refuses offsets past this.
const MAX_OFFSET: u64 = 10_000;
const MAX_QUERY: usize = 200;

#[model]
pub struct SearchPlugins {
    pub id: String,
    #[serde(default)]
    pub query: String,
    pub category: Option<String>,
    pub sort: Option<String>,
    #[serde(default)]
    pub page: u64,
    /// Also show projects not made for the server's game version.
    #[serde(default)]
    pub incompatible: bool,
}

#[model]
pub struct ProjectRef {
    pub id: String,
    pub project: String,
    /// Selected when listed, such as the newest version for an update.
    pub preferred: Option<String>,
}

#[model]
pub struct VersionRef {
    pub id: String,
    pub version: String,
}

#[action(guard = signed_in)]
async fn search_plugins(ctx: Ctx, input: SearchPlugins) -> Result<CatalogResults> {
    let target = target_of(&ctx, &input.id).await?;
    let query: String = input.query.trim().chars().take(MAX_QUERY).collect();
    let category = input.category.as_deref().filter(|category| CATEGORIES.contains(category));
    let service = &ctx.state::<Plugins>().service;
    if target.platform.software.is_rust() {
        let sort = input.sort.as_deref().unwrap_or_default();
        let found = service.umod().search(&query, sort, input.page.min(MAX_OFFSET)).await?;
        return Ok(CatalogResults {
            hits: found.data.iter().map(|plugin| CatalogHit::new(plugin.clone().hit(), &target.platform)).collect(),
            total: found.total,
        });
    }
    let sort = input.sort.as_deref().filter(|sort| SORTS.contains(sort)).unwrap_or("relevance");
    let offset = input.page.saturating_mul(PAGE_SIZE).min(MAX_OFFSET);
    let facets = search_facets(&target.platform, category, input.incompatible);
    let page = service.catalog().search(&query, &facets, sort, offset, PAGE_SIZE).await?;
    Ok(CatalogResults {
        hits: page.hits.into_iter().map(|hit| CatalogHit::new(hit, &target.platform)).collect(),
        total: page.total_hits,
    })
}

#[action(guard = signed_in)]
async fn plugin_versions(ctx: Ctx, input: ProjectRef) -> Result<ProjectVersions> {
    let target = target_of(&ctx, &input.id).await?;
    let service = &ctx.state::<Plugins>().service;
    if target.platform.software.is_rust() {
        let plugin = service.umod().plugin(&input.project).await?.ok_or_else(Error::not_found)?;
        let (project, versions) = page(&plugin);
        let selected = versions.first().map(|version| version.id.clone());
        let versions = versions.iter().map(|version| VersionDetail::new(version, true)).collect();
        return Ok(ProjectVersions { project: ProjectSummary::from(&project), versions, selected });
    }
    let catalog = service.catalog();
    let project = catalog.project(&input.project).await?;
    // Every version for the server's loaders, whatever its game version: the dialog marks compatibility.
    let versions = catalog.versions(&project.id, target.platform.software.loaders()).await?;
    let selected =
        default_version(&versions, input.preferred.as_deref(), &target.platform).map(|version| version.id.clone());
    let versions = versions
        .iter()
        .map(|version| VersionDetail::new(version, target.platform.fits(&version.game_versions)))
        .collect();
    Ok(ProjectVersions { project: ProjectSummary::from(&project), versions, selected })
}

#[action(guard = signed_in)]
async fn plugin_dependencies(ctx: Ctx, input: VersionRef) -> Result<DependencyView> {
    let target = target_of(&ctx, &input.id).await?;
    let service = &ctx.state::<Plugins>().service;
    let preview = service.dependencies(&target, &ctx.state::<Machines>().service, &input.version).await?;
    Ok(DependencyView::from(preview))
}
