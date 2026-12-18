//! Loaders of the server pages: the list, the egg picker and form for a new server, and the tabs of one server.

use voltrs::prelude::*;

use super::forms::EggForm;
use super::view::{MachineKind, OnDemandPanel, PlayersView, ServerView};
use crate::auth::domain::User;
use crate::auth::presentation::guards::{current_user, signed_in};
use crate::bridges::presentation::view::BridgePanel;
use crate::clouds::presentation::plan::{CloudPlan, plan};
use crate::domains::presentation::{DomainPanel, panel as domain_panel};
use crate::games::Games;
use crate::games::domain::EggSummary;
use crate::lifecycle::Lifecycle;
use crate::machines::Machines;
use crate::servers::Servers;
use crate::servers::application::{
    DEFAULT_IDLE_AFTER, DEFAULT_MEMORY_MB, DEFAULT_PORT, MAX_IDLE_AFTER, MAX_MEMORY_MB, MIN_MEMORY_MB, MIN_PORT,
};
use crate::storage::Storage;

const PER_PAGE: u64 = 24;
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
async fn machine_choices(ctx: &Ctx, owner_id: &str) -> Result<Vec<MachineChoice>> {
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
    /// The server owner's machines.
    machines: Vec<MachineChoice>,
    cloud: Option<CloudPlan>,
    /// The server's bridge and where players connect.
    bridge: BridgePanel,
    on_demand: OnDemandPanel,
    /// The server's name in a DNS zone; `None` when domains are off on this instance.
    domain: Option<DomainPanel>,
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
    let viewer = current_user(&ctx)?;
    let service = &ctx.state::<Servers>().service;
    let filter: ListFilter = ctx.query().unwrap_or_default();
    let mut page = filter.page.unwrap_or(1).clamp(1, MAX_PAGE);
    let mut result = service.list(&viewer, (page - 1) * PER_PAGE, PER_PAGE).await?;
    let pages = result.total.div_ceil(PER_PAGE).max(1);
    if page > pages {
        page = pages;
        result = service.list(&viewer, (page - 1) * PER_PAGE, PER_PAGE).await?;
    }
    let machines = &ctx.state::<Machines>().service;
    let mut servers = Vec::with_capacity(result.servers.len());
    for server in result.servers {
        let run = service.run(&server, machines).await?;
        servers.push(ServerView::new(server, run, None));
    }
    Ok(ServersPage { viewer, servers, total: result.total, page, pages })
}

#[loader("/servers/new", guard = signed_in)]
async fn pick(ctx: Ctx) -> Result<EggPickerPage> {
    let filter: PickerFilter = ctx.query().unwrap_or_default();
    let query = filter.q.unwrap_or_default();
    let catalog = &ctx.state::<Games>().catalog;
    let mut page = filter.page.unwrap_or(1).clamp(1, MAX_PAGE);
    let mut result = catalog.list(&query, (page - 1) * PER_PAGE, PER_PAGE).await?;
    let pages = result.total.div_ceil(PER_PAGE).max(1);
    if page > pages {
        page = pages;
        result = catalog.list(&query, (page - 1) * PER_PAGE, PER_PAGE).await?;
    }
    Ok(EggPickerPage { viewer: current_user(&ctx)?, eggs: result.eggs, query, page, pages })
}

#[loader("/servers/new/[egg]", guard = signed_in)]
async fn new(ctx: Ctx) -> Result<NewServerPage> {
    let id = ctx.param("egg").unwrap_or_default().to_owned();
    let egg = ctx.state::<Games>().catalog.egg(&id).await?.ok_or_else(Error::not_found)?;
    let viewer = current_user(&ctx)?;
    let machines = machine_choices(&ctx, &viewer.id).await?;
    let cloud = plan(&ctx, &viewer.id).await?;
    let egg = EggForm::new(&egg, &[]);
    Ok(NewServerPage { viewer, egg, memory: LIMITS, ports: PORTS, idle: IDLE, machines, cloud })
}

/// The server `id` from the path, with the forms of its egg, for every tab of a server's page.
pub(crate) async fn detail(ctx: &Ctx) -> Result<ServerDetailPage> {
    let viewer = current_user(ctx)?;
    let id = ctx.param("id").unwrap_or_default().to_owned();
    let service = &ctx.state::<Servers>().service;
    let server = service.visible(&viewer, &id).await?;
    let egg = ctx.state::<Games>().catalog.egg(&server.egg_id).await?.map(|egg| EggForm::new(&egg, &server.variables));
    // An admin places a server on its owner's machines, not on their own.
    let machines = machine_choices(ctx, &server.owner_id).await?;
    let fleet = &ctx.state::<Machines>().service;
    let run = service.run(&server, fleet).await?;
    let cloud = plan(ctx, &server.owner_id).await?;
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
    let server = ServerView::new(server, run, players);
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
    })
}

#[loader("/servers/[id]", guard = signed_in)]
async fn overview(ctx: Ctx) -> Result<ServerDetailPage> {
    detail(&ctx).await
}

#[loader("/servers/[id]/settings", guard = signed_in)]
async fn settings(ctx: Ctx) -> Result<ServerDetailPage> {
    detail(&ctx).await
}

#[loader("/servers/[id]/game", guard = signed_in)]
async fn game(ctx: Ctx) -> Result<ServerDetailPage> {
    detail(&ctx).await
}
