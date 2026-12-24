//! Actions of the catalogue: search, a pack with its versions, and what a version needs.

use voltrs::prelude::*;

use crate::auth::presentation::guards::{current_user, signed_in};
use crate::curseforge::CurseForge;
use crate::packs::Packs;
use crate::packs::domain::{
    Category, Loader, PackCard, PackDetails, PackPreview, PackQuery, PackSort, PackSource, PackVersion,
};

const MAX_QUERY: usize = 200;
const MAX_VERSION: usize = 20;

/// What to look for. Every field may be left out.
#[model]
pub struct SearchPacks {
    /// `modrinth`, `curseforge`, `ftb` or `technic`; all when left out. `file` finds the viewer's own packs.
    /// Technic only finds packs by name.
    pub source: Option<PackSource>,
    #[serde(default)]
    pub query: String,
    pub category: Option<String>,
    pub loader: Option<Loader>,
    pub game_version: Option<String>,
    /// `popular`, `downloads`, `updated` or `newest`.
    pub sort: Option<String>,
    #[serde(default)]
    pub page: u32,
}

#[model]
pub struct PackResults {
    packs: Vec<PackCard>,
    more: bool,
    /// Why one of the sources is missing from the results.
    problems: Vec<String>,
    /// False when this instance has no CurseForge key, so it was not searched.
    curseforge_ready: bool,
}

#[model]
pub struct PackRef {
    pub source: PackSource,
    pub project: String,
    #[serde(default)]
    pub page: usize,
}

#[model]
pub struct PackVersions {
    /// Newest first.
    versions: Vec<PackVersion>,
    more: bool,
}

#[model]
pub struct PackVersionRef {
    pub source: PackSource,
    pub project: String,
    pub version: String,
}

#[model]
pub struct PackChangelog {
    /// Cleaned HTML; empty when the author wrote none.
    html: String,
}

#[action(guard = signed_in)]
async fn search_packs(ctx: Ctx, input: SearchPacks) -> Result<PackResults> {
    let query = PackQuery {
        text: input.query.trim().chars().take(MAX_QUERY).collect(),
        category: input.category.as_deref().and_then(Category::find),
        loader: input.loader,
        game_version: input.game_version.filter(|version| {
            !version.is_empty()
                && version.len() <= MAX_VERSION
                && version.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-'))
        }),
        sort: input.sort.as_deref().and_then(PackSort::parse).unwrap_or_default(),
        page: input.page,
    };
    let packs = ctx.state::<Packs>().service();
    let found = match input.source {
        Some(PackSource::File) => packs.search_library(&current_user(&ctx)?.id, &query).await?,
        source => packs.search(source, &query).await?,
    };
    let curseforge_ready = ctx.state::<CurseForge>().service.ready().await?;
    Ok(PackResults { packs: found.cards, more: found.more, problems: found.problems, curseforge_ready })
}

#[action(guard = signed_in)]
async fn read_pack(ctx: Ctx, input: PackRef) -> Result<PackDetails> {
    ctx.state::<Packs>().service().details(input.source, &input.project).await
}

#[action(guard = signed_in)]
async fn pack_versions(ctx: Ctx, input: PackRef) -> Result<PackVersions> {
    let slice = ctx.state::<Packs>().service().versions(input.source, &input.project, input.page).await?;
    Ok(PackVersions { versions: slice.items, more: slice.more })
}

#[action(guard = signed_in)]
async fn pack_changelog(ctx: Ctx, input: PackVersionRef) -> Result<PackChangelog> {
    let html = ctx.state::<Packs>().service().changelog(input.source, &input.project, &input.version).await?;
    Ok(PackChangelog { html })
}

/// What a server of this version gets: loader, Java, mods, download size, memory, and what is left out.
#[action(guard = signed_in)]
async fn plan_pack(ctx: Ctx, input: PackVersionRef) -> Result<PackPreview> {
    ctx.state::<Packs>().service().preview(input.source, &input.project, &input.version).await
}
