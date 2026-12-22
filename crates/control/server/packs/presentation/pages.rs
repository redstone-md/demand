//! Loaders of the catalogue and of the form that makes a server from a pack. Neither asks an outside site for
//! the pack itself: the pages do, so a slow or missing source leaves them usable.

use voltrs::prelude::*;

use crate::access::domain::Capability;
use crate::access::presentation::owners::{OwnerChoice, owner_choices, owner_for};
use crate::app::page_query;
use crate::auth::domain::{Role, User};
use crate::auth::presentation::guards::{current_actor, current_user, signed_in};
use crate::clouds::presentation::plan::{CloudPlan, plan};
use crate::curseforge::CurseForge;
use crate::games::Games;
use crate::games::domain::GameEntry;
use crate::packs::Packs;
use crate::packs::domain::{CATEGORIES, PackSource};
use crate::servers::presentation::pages::{LIMITS, MachineChoice, MemoryLimits, machine_choices};

/// The only game with packs so far.
const GAME: &str = "minecraft";

#[model]
pub struct PackCategory {
    id: String,
    /// Where it can be filtered by.
    sources: Vec<PackSource>,
}

#[model]
struct PackCataloguePage {
    viewer: User,
    game: GameEntry,
    categories: Vec<PackCategory>,
    /// Newest first; empty while Modrinth, which lists them, is down.
    game_versions: Vec<String>,
    curseforge_ready: bool,
    /// Whether the viewer may add a CurseForge key.
    can_add_key: bool,
}

#[model]
struct NewPackServerPage {
    viewer: User,
    owner: String,
    owners: Vec<OwnerChoice>,
    game: GameEntry,
    source: PackSource,
    project: String,
    /// The version from `?version=`; the newest one when absent.
    version: Option<String>,
    memory: MemoryLimits,
    machines: Vec<MachineChoice>,
    cloud: Option<CloudPlan>,
}

async fn game(ctx: &Ctx) -> Result<GameEntry> {
    let id = ctx.param("game").filter(|id| *id == GAME).ok_or_else(Error::not_found)?;
    ctx.state::<Games>().catalog.family(id).await
}

#[loader("/servers/new/in/[game]/packs", guard = signed_in)]
async fn catalogue(ctx: Ctx) -> Result<PackCataloguePage> {
    let viewer = current_user(&ctx)?;
    let categories = CATEGORIES.iter().map(|category| PackCategory {
        id: category.id.into(),
        sources: [category.modrinth.map(|_| PackSource::Modrinth), category.curseforge.map(|_| PackSource::Curseforge)]
            .into_iter()
            .flatten()
            .collect(),
    });
    Ok(PackCataloguePage {
        game: game(&ctx).await?,
        categories: categories.collect(),
        game_versions: ctx.state::<Packs>().service().game_versions().await,
        curseforge_ready: ctx.state::<CurseForge>().service.ready().await?,
        can_add_key: viewer.role == Role::Admin,
        viewer,
    })
}

#[loader("/servers/new/in/[game]/packs/[source]/[project]", guard = signed_in)]
async fn new(ctx: Ctx) -> Result<NewPackServerPage> {
    let game = game(&ctx).await?;
    let source = ctx.param("source").and_then(PackSource::parse).ok_or_else(Error::not_found)?;
    let project = ctx.param("project").unwrap_or_default().to_owned();
    let actor = current_actor(&ctx)?;
    let owner = owner_for(&ctx, &actor, page_query(&ctx, "owner").as_deref(), Capability::ServerCreateDelete).await?;
    Ok(NewPackServerPage {
        machines: machine_choices(&ctx, &owner.id).await?,
        cloud: plan(&ctx, &owner.id).await?,
        owners: owner_choices(&ctx, &actor, Capability::ServerCreateDelete).await?,
        owner: owner.id,
        viewer: actor.user,
        game,
        source,
        project,
        version: page_query(&ctx, "version").filter(|version| !version.is_empty()),
        memory: LIMITS,
    })
}
