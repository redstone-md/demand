//! The catalogue page and its import and delete actions. Admins import.

use voltrs::prelude::*;

use crate::app::Notice;
use crate::auth::domain::{Role, User};
use crate::auth::presentation::guards::{admin, current_user, signed_in};
use crate::games::Games;
use crate::games::application::MAX_EGG_BYTES;
use crate::games::domain::{EggSummary, GameEntry};

#[model]
struct GamesPage {
    viewer: User,
    games: Vec<GameEntry>,
    page: u64,
    pages: u64,
    query: String,
    /// Whether the viewer may import and remove eggs.
    can_manage: bool,
}

/// A game with several server programs.
#[model]
struct FamilyPage {
    viewer: User,
    game: GameEntry,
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
    let list = ctx.state::<Games>().catalog.games(&query, filter.page.unwrap_or(1)).await?;
    let viewer = current_user(&ctx)?;
    Ok(GamesPage {
        can_manage: viewer.role == Role::Admin,
        viewer,
        games: list.games,
        page: list.page,
        pages: list.pages,
        query,
    })
}

#[loader("/games/in/[game]", guard = signed_in)]
async fn family(ctx: Ctx) -> Result<FamilyPage> {
    let viewer = current_user(&ctx)?;
    let game = ctx.state::<Games>().catalog.family(ctx.param("game").unwrap_or_default()).await?;
    Ok(FamilyPage { can_manage: viewer.role == Role::Admin, viewer, game })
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
