//! The catalogue page and its import and delete actions. Admins import.

use voltrs::prelude::*;

use crate::app::Notice;
use crate::auth::domain::{Role, User};
use crate::auth::presentation::guards::{admin, current_user, signed_in};
use crate::games::Games;
use crate::games::application::MAX_EGG_BYTES;
use crate::games::domain::EggSummary;

const PER_PAGE: u64 = 60;
const MAX_PAGE: u64 = 1_000_000;

#[model]
struct GamesPage {
    viewer: User,
    eggs: Vec<EggSummary>,
    total: u64,
    page: u64,
    pages: u64,
    query: String,
    /// Whether the viewer may import and remove eggs.
    can_manage: bool,
}

#[model]
#[derive(Default)]
struct EggFilter {
    q: Option<String>,
    page: Option<u64>,
}

#[model]
pub struct ImportEggUrl {
    pub url: String,
}

#[model]
pub struct ImportEggFile {
    pub file: File,
}

#[model]
pub struct DeleteEgg {
    pub id: String,
}

#[loader("/games", guard = signed_in)]
async fn catalogue(ctx: Ctx) -> Result<GamesPage> {
    let filter: EggFilter = ctx.query().unwrap_or_default();
    let query = filter.q.unwrap_or_default();
    // Capped so the SQL offset stays well inside the range every database accepts.
    let mut page = filter.page.unwrap_or(1).clamp(1, MAX_PAGE);
    let catalog = &ctx.state::<Games>().catalog;
    let mut result = catalog.list(&query, (page - 1) * PER_PAGE, PER_PAGE).await?;
    let pages = result.total.div_ceil(PER_PAGE).max(1);
    if page > pages {
        // A page past the end (a stale link, a removed egg) shows the last page instead of an empty catalogue.
        page = pages;
        result = catalog.list(&query, (page - 1) * PER_PAGE, PER_PAGE).await?;
    }
    let viewer = current_user(&ctx)?;
    Ok(GamesPage {
        can_manage: viewer.role == Role::Admin,
        viewer,
        pages,
        eggs: result.eggs,
        total: result.total,
        page,
        query,
    })
}

#[action(guard = signed_in, guard = admin)]
async fn import_egg_url(ctx: Ctx, input: ImportEggUrl) -> Result<Notice> {
    let egg = ctx.state::<Games>().catalog.import_url(&input.url, &current_user(&ctx)?).await?;
    ctx.revalidate_path("/games");
    Ok(imported(&egg))
}

#[action(guard = signed_in, guard = admin)]
async fn import_egg_file(ctx: Ctx, input: ImportEggFile) -> Result<Notice> {
    if input.file.len() > MAX_EGG_BYTES {
        return Err(Error::validation([("file", "The egg is larger than 1 MiB")]));
    }
    let source = String::from_utf8(input.file.bytes.to_vec())
        .map_err(|_| Error::validation([("file", "Choose a JSON or YAML egg file")]))?;
    let egg = ctx.state::<Games>().catalog.import(source, &current_user(&ctx)?).await?;
    ctx.revalidate_path("/games");
    Ok(imported(&egg))
}

#[action(guard = signed_in, guard = admin)]
async fn delete_egg(ctx: Ctx, input: DeleteEgg) -> Result<()> {
    ctx.state::<Games>().catalog.delete(&input.id).await?;
    ctx.revalidate_path("/games");
    // Also leaves the page of the removed egg.
    Err(redirect("/games"))
}

fn imported(egg: &EggSummary) -> Notice {
    Notice { message: format!("Imported {} by {}.", egg.name, egg.author) }
}
