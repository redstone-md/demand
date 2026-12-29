//! Loaders of the pages that make a server: the game, its editions and the form.

use voltrs::prelude::*;

use super::forms::EggForm;
use super::pages::{IDLE, IdleLimits, LIMITS, MachineChoice, MemoryLimits, PORTS, PortLimits, machine_choices};
use crate::access::domain::Capability;
use crate::access::presentation::owners::{OwnerChoice, owner_choices, owner_for};
use crate::app::page_query;
use crate::art::Art;
use crate::art::domain::Subject;
use crate::auth::domain::User;
use crate::auth::presentation::guards::{current_actor, current_user, signed_in};
use crate::clouds::presentation::plan::{CloudPlan, plan};
use crate::games::domain::GameEntry;
use crate::games::{Games, guide};
use crate::machines::Machines;
use crate::servers::Servers;
use crate::servers::application::DEFAULT_PORT;
use crate::servers::domain::{GameDirectory, ServerVariable, free_port, suggest_ports};

#[model]
struct GamePickerPage {
    viewer: User,
    games: Vec<GameEntry>,
    query: String,
    page: u64,
    pages: u64,
}

/// The server programs of one game, for the step after picking it.
#[model]
struct EditionPickerPage {
    viewer: User,
    game: GameEntry,
}

#[model]
struct NewServerPage {
    viewer: User,
    /// Whose account the server goes to, from `?owner=`, and the accounts the viewer may create in.
    owner: String,
    owners: Vec<OwnerChoice>,
    egg: EggForm,
    memory: MemoryLimits,
    ports: PortLimits,
    idle: IdleLimits,
    machines: Vec<MachineChoice>,
    /// What automatic placement in the owner's clouds would pick; `None` without cloud accounts.
    cloud: Option<CloudPlan>,
}

#[model]
#[derive(Default)]
struct PickerFilter {
    q: Option<String>,
    page: Option<u64>,
}

#[loader("/servers/new", guard = signed_in)]
async fn pick(ctx: Ctx) -> Result<GamePickerPage> {
    let filter: PickerFilter = ctx.query().unwrap_or_default();
    let query = filter.q.unwrap_or_default();
    let list = ctx.state::<Games>().catalog.games(&query, filter.page.unwrap_or(1)).await?;
    Ok(GamePickerPage { viewer: current_user(&ctx)?, games: list.games, query, page: list.page, pages: list.pages })
}

#[loader("/servers/new/in/[game]", guard = signed_in)]
async fn pick_edition(ctx: Ctx) -> Result<EditionPickerPage> {
    let game = ctx.state::<Games>().catalog.family(ctx.param("game").unwrap_or_default()).await?;
    Ok(EditionPickerPage { viewer: current_user(&ctx)?, game })
}

#[loader("/servers/new/[egg]", guard = signed_in)]
async fn new(ctx: Ctx) -> Result<NewServerPage> {
    let id = ctx.param("egg").unwrap_or_default().to_owned();
    let actor = current_actor(&ctx)?;
    let owner = owner_for(&ctx, &actor, page_query(&ctx, "owner").as_deref(), Capability::ServerCreateDelete).await?;
    let machines = machine_choices(&ctx, &owner.id).await?;
    let (egg, port) = new_form(&ctx, &owner.id, &id).await?;
    let cloud = plan(&ctx, &owner.id, ctx.state::<Games>().catalog.disk_gb(&id).await?).await?;
    let owners = owner_choices(&ctx, &actor, Capability::ServerCreateDelete).await?;
    let viewer = actor.user;
    Ok(NewServerPage {
        viewer,
        owner: owner.id,
        owners,
        egg,
        memory: LIMITS,
        ports: PortLimits { default: port, ..PORTS },
        idle: IDLE,
        machines,
        cloud,
    })
}

/// The form of a new server of egg `id`, with ports `owner_id` has free, and the port players get.
pub(crate) async fn new_form(ctx: &Ctx, owner_id: &str, id: &str) -> Result<(EggForm, u16)> {
    let egg = ctx.state::<Games>().catalog.egg(id).await?.ok_or_else(Error::not_found)?;
    let fleet = &ctx.state::<Machines>().service;
    let taken = ctx.state::<Servers>().service.taken_ports(owner_id, fleet).await?;
    let port = free_port(&egg, DEFAULT_PORT, &taken).unwrap_or(DEFAULT_PORT);
    let mut suggested = suggest_ports(&egg, port, &taken);
    let invented = guide(id).generated(&egg).map(|(env, value)| ServerVariable { env, value }).collect::<Vec<_>>();
    suggested.extend(invented);
    let art = ctx.state::<Art>().service.view(Subject { server_id: None, egg_id: id, egg_name: &egg.name }).await?;
    Ok((EggForm::new(&egg, &suggested, art), port))
}
