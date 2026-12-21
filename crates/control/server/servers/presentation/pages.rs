//! Loaders of the server pages: the list, the egg picker and form for a new server, and the tabs of one server.

use voltrs::prelude::*;

use super::forms::EggForm;
use super::view::{MachineKind, OnDemandPanel, PlayersView, ServerView};
use crate::access::domain::{Actor, Capability};
use crate::access::presentation::owners::{OwnerChoice, OwnerNames, owner_choices, owner_for};
use crate::app::page_query;
use crate::art::Art;
use crate::art::domain::{ArtView, Subject};
use crate::auth::domain::User;
use crate::auth::presentation::guards::{current_actor, current_user, signed_in};
use crate::bridges::presentation::view::BridgePanel;
use crate::clouds::presentation::plan::{CloudPlan, plan};
use crate::domains::presentation::{DomainPanel, panel as domain_panel};
use crate::games::Games;
use crate::games::domain::EggSummary;
use crate::libraries::presentation::view::LibraryPanel;
use crate::lifecycle::Lifecycle;
use crate::machines::Machines;
use crate::servers::Servers;
use crate::servers::application::{
    DEFAULT_IDLE_AFTER, DEFAULT_MEMORY_MB, DEFAULT_PORT, MAX_IDLE_AFTER, MAX_MEMORY_MB, MIN_MEMORY_MB, MIN_PORT,
};
use crate::servers::domain::{PublicAddress, Server};
use crate::storage::Storage;

const PER_PAGE: u64 = 24;
/// The picker is a shelf filtered by genre in the browser, so one page holds a whole usual catalogue.
const EGGS_PER_PAGE: u64 = 60;
const MAX_PAGE: u64 = 1_000_000;

/// Memory bounds the forms show; the server checks them again.
#[model]
pub struct MemoryLimits {
    pub min: u32,
    pub max: u32,
    pub default: u32,
}

const LIMITS: MemoryLimits = MemoryLimits { min: MIN_MEMORY_MB, max: MAX_MEMORY_MB, default: DEFAULT_MEMORY_MB };

/// Port bounds the forms show.
#[model]
pub struct PortLimits {
    pub min: u16,
    pub default: u16,
}

const PORTS: PortLimits = PortLimits { min: MIN_PORT, default: DEFAULT_PORT };

/// Bounds of the minutes without players before a server stops; 0 never stops it.
#[model]
pub struct IdleLimits {
    pub max: u32,
    pub default: u32,
}

const IDLE: IdleLimits = IdleLimits { max: MAX_IDLE_AFTER, default: DEFAULT_IDLE_AFTER };

/// A machine the owner can place a server on.
#[model]
pub struct MachineChoice {
    pub id: String,
    pub name: String,
    pub online: bool,
}

/// The owner's machines, by name.
pub(crate) async fn machine_choices(ctx: &Ctx, owner_id: &str) -> Result<Vec<MachineChoice>> {
    let machines = ctx.state::<Machines>().service.owned_by(owner_id).await?;
    Ok(machines
        .into_iter()
        .map(|state| MachineChoice { id: state.machine.id, name: state.machine.name, online: state.live.is_some() })
        .collect())
}

#[model]
struct ServersPage {
    viewer: User,
    servers: Vec<ServerView>,
    total: u64,
    page: u64,
    pages: u64,
}

#[model]
struct EggPickerPage {
    viewer: User,
    eggs: Vec<EggSummary>,
    query: String,
    page: u64,
    pages: u64,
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
pub(crate) struct ServerDetailPage {
    viewer: User,
    server: ServerView,
    /// `None` when the egg left the catalogue; the settings are then read-only.
    egg: Option<EggForm>,
    memory: MemoryLimits,
    ports: PortLimits,
    idle: IdleLimits,
    /// The server owner's machines; empty unless the viewer may change the settings.
    machines: Vec<MachineChoice>,
    cloud: Option<CloudPlan>,
    /// The server's bridge and where players connect.
    bridge: BridgePanel,
    on_demand: OnDemandPanel,
    /// The server's name in a DNS zone; `None` when domains are off on this instance.
    domain: Option<DomainPanel>,
    /// The library the server shares running places with.
    library: Option<LibraryPanel>,
}

#[model]
#[derive(Default)]
struct ListFilter {
    page: Option<u64>,
}

#[model]
#[derive(Default)]
struct PickerFilter {
    q: Option<String>,
    page: Option<u64>,
}

#[loader("/servers", guard = signed_in)]
async fn list(ctx: Ctx) -> Result<ServersPage> {
    let actor = current_actor(&ctx)?;
    let filter: ListFilter = ctx.query().unwrap_or_default();
    let mut page = filter.page.unwrap_or(1).clamp(1, MAX_PAGE);
    let (mut servers, total) = server_views(&ctx, &actor, (page - 1) * PER_PAGE, PER_PAGE).await?;
    let pages = total.div_ceil(PER_PAGE).max(1);
    if page > pages {
        page = pages;
        (servers, _) = server_views(&ctx, &actor, (page - 1) * PER_PAGE, PER_PAGE).await?;
    }
    Ok(ServersPage { viewer: actor.user, servers, total, page, pages })
}

/// A page of the servers `actor` may see, newest first, with their state and players, and how many there are.
pub(crate) async fn server_views(ctx: &Ctx, actor: &Actor, offset: u64, limit: u64) -> Result<(Vec<ServerView>, u64)> {
    let result = ctx.state::<Servers>().service.list(actor, offset, limit).await?;
    let mut names = OwnerNames::default();
    let mut servers = Vec::with_capacity(result.servers.len());
    let subjects: Vec<_> = result.servers.iter().map(ServerView::art_subject).collect();
    let art = ctx.state::<Art>().service.views(&subjects).await?;
    for (server, art) in result.servers.into_iter().zip(art) {
        servers.push(server_view(ctx, actor, &mut names, server, art).await?);
    }
    Ok((servers, result.total))
}

/// One server as `actor` sees it, with its state and players.
pub(crate) async fn server_view(
    ctx: &Ctx,
    actor: &Actor,
    names: &mut OwnerNames,
    server: Server,
    art: ArtView,
) -> Result<ServerView> {
    let machines = &ctx.state::<Machines>().service;
    let run = ctx.state::<Servers>().service.run(&server, machines).await?;
    let players = PlayersView::of(&server, machines, &ctx.state::<Lifecycle>().idle);
    let owner = names.of(ctx, actor, &server.owner_id).await?;
    let capabilities = actor.capabilities(&server.owner_id, Some(&server.id));
    Ok(ServerView::new(server, run, players, art).for_viewer(owner, capabilities))
}

#[loader("/servers/new", guard = signed_in)]
async fn pick(ctx: Ctx) -> Result<EggPickerPage> {
    let filter: PickerFilter = ctx.query().unwrap_or_default();
    let query = filter.q.unwrap_or_default();
    let catalog = &ctx.state::<Games>().catalog;
    let mut page = filter.page.unwrap_or(1).clamp(1, MAX_PAGE);
    let mut result = catalog.list(&query, (page - 1) * EGGS_PER_PAGE, EGGS_PER_PAGE).await?;
    let pages = result.total.div_ceil(EGGS_PER_PAGE).max(1);
    if page > pages {
        page = pages;
        result = catalog.list(&query, (page - 1) * EGGS_PER_PAGE, EGGS_PER_PAGE).await?;
    }
    Ok(EggPickerPage { viewer: current_user(&ctx)?, eggs: result.eggs, query, page, pages })
}

#[loader("/servers/new/[egg]", guard = signed_in)]
async fn new(ctx: Ctx) -> Result<NewServerPage> {
    let id = ctx.param("egg").unwrap_or_default().to_owned();
    let egg = ctx.state::<Games>().catalog.egg(&id).await?.ok_or_else(Error::not_found)?;
    let actor = current_actor(&ctx)?;
    let owner = owner_for(&ctx, &actor, page_query(&ctx, "owner").as_deref(), Capability::ServerCreateDelete).await?;
    let machines = machine_choices(&ctx, &owner.id).await?;
    let cloud = plan(&ctx, &owner.id).await?;
    let subject = Subject { server_id: None, egg_id: &id, egg_name: &egg.name };
    let art = ctx.state::<Art>().service.view(subject).await?;
    let egg = EggForm::new(&egg, &[], art);
    let owners = owner_choices(&ctx, &actor, Capability::ServerCreateDelete).await?;
    let viewer = actor.user;
    Ok(NewServerPage {
        viewer,
        owner: owner.id,
        owners,
        egg,
        memory: LIMITS,
        ports: PORTS,
        idle: IDLE,
        machines,
        cloud,
    })
}

/// The server `id` from the path, with the forms of its egg, for every tab of a server's page. The viewer
/// needs `capability` on it; the forms carry the owner's machines only when they may change the settings.
pub(crate) async fn detail(ctx: &Ctx, capability: Capability) -> Result<ServerDetailPage> {
    let actor = current_actor(ctx)?;
    let id = ctx.param("id").unwrap_or_default().to_owned();
    let service = &ctx.state::<Servers>().service;
    let server = service.authorize(&actor, &id, capability).await?;
    let owner = OwnerNames::default().of(ctx, &actor, &server.owner_id).await?;
    let capabilities = actor.capabilities(&server.owner_id, Some(&server.id));
    let settings = capabilities.contains(&Capability::ServerSettings);
    let egg = ctx.state::<Games>().catalog.egg(&server.egg_id).await?;
    let subject = ServerView::art_subject(&server);
    let egg_name = egg.as_ref().map_or(subject.egg_name, |egg| egg.name.as_str());
    let of_egg = Subject { server_id: None, egg_name, ..subject };
    let mut art = ctx.state::<Art>().service.views(&[subject, of_egg]).await?.into_iter();
    let (art, egg_art) = (art.next().unwrap_or_default(), art.next().unwrap_or_default());
    let egg = egg.map(|egg| EggForm::new(&egg, &server.variables, egg_art));
    // Members and admins place a server on its owner's machines, not on their own.
    let machines = if settings { machine_choices(ctx, &server.owner_id).await? } else { Vec::new() };
    let fleet = &ctx.state::<Machines>().service;
    let run = service.run(&server, fleet).await?;
    let cloud = if settings { plan(ctx, &server.owner_id).await? } else { None };
    let players = PlayersView::of(&server, fleet, &ctx.state::<Lifecycle>().idle);
    let bridge = BridgePanel::of(ctx, &server).await?;
    let ondemand = &ctx.state::<Lifecycle>().ondemand;
    let has_backup_target = match &ctx.state::<Storage>().service {
        Some(storage) => storage.has_target(&server.id).await?,
        None => false,
    };
    let machine = MachineKind::of(&server, fleet).await?;
    let on_demand = OnDemandPanel {
        policy: ondemand.policy(&server).await?,
        has_backup_target,
        machine,
        activity: ondemand.activity(&server.id),
    };
    let domain = domain_panel(ctx, &server).await;
    let named = domain.as_ref().and_then(|panel| panel.connect.clone());
    let address = named.or_else(|| bridge.address.as_ref().and_then(PublicAddress::joined));
    let domain = domain.filter(|_| settings);
    let library = LibraryPanel::of(ctx, &actor, &server).await?;
    let server = ServerView::new(server, run, players, art).for_viewer(owner, capabilities).at(address);
    let viewer = actor.user;
    Ok(ServerDetailPage {
        viewer,
        server,
        egg,
        memory: LIMITS,
        ports: PORTS,
        idle: IDLE,
        machines,
        cloud,
        bridge,
        on_demand,
        domain,
        library,
    })
}

#[loader("/servers/[id]", guard = signed_in)]
async fn overview(ctx: Ctx) -> Result<ServerDetailPage> {
    detail(&ctx, Capability::ServerView).await
}

#[loader("/servers/[id]/settings", guard = signed_in)]
async fn settings(ctx: Ctx) -> Result<ServerDetailPage> {
    detail(&ctx, Capability::ServerSettings).await
}

#[loader("/servers/[id]/game", guard = signed_in)]
async fn game(ctx: Ctx) -> Result<ServerDetailPage> {
    detail(&ctx, Capability::ServerSettings).await
}
