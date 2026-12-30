//! Loaders of the server pages: the list and the tabs of one server.

use voltrs::prelude::*;

use super::forms::EggForm;
use super::list::server_views;
use super::view::{MachineKind, OnDemandPanel, PlayersView, ServerView};
use crate::access::domain::Capability;
use crate::access::presentation::owners::OwnerNames;
use crate::art::Art;
use crate::art::domain::Subject;
use crate::auth::domain::User;
use crate::auth::presentation::guards::{current_actor, signed_in};
use crate::bridges::presentation::view::BridgePanel;
use crate::clouds::presentation::plan::{CloudPlan, plan};
use crate::crashes::presentation::CrashPanel;
use crate::domains::presentation::{DomainPanel, panel as domain_panel};
use crate::games::Games;
use crate::lifecycle::Lifecycle;
use crate::machines::Machines;
use crate::machines::domain::ServerRun;
use crate::moves::presentation::SafetyPanel;
use crate::packs::presentation::change::takes_packs;
use crate::packs::presentation::server::ServerPackView;
use crate::room::presentation::hint::{RoomPanel, StartHint};
use crate::room::presentation::machine::MachineRoom;
use crate::room::presentation::servers::room_of;
use crate::servers::Servers;
use crate::servers::application::{
    DEFAULT_IDLE_AFTER, DEFAULT_MEMORY_MB, DEFAULT_PORT, MAX_IDLE_AFTER, MAX_MEMORY_MB, MIN_MEMORY_MB,
};
use crate::servers::domain::{MIN_PORT, PublicAddress};

const PER_PAGE: u64 = 24;
const MAX_PAGE: u64 = 1_000_000;

/// Memory bounds the forms show; the server checks them again.
#[model]
pub struct MemoryLimits {
    pub min: u32,
    pub max: u32,
    pub default: u32,
}

pub(crate) const LIMITS: MemoryLimits =
    MemoryLimits { min: MIN_MEMORY_MB, max: MAX_MEMORY_MB, default: DEFAULT_MEMORY_MB };

/// Port bounds the forms show.
#[model]
pub struct PortLimits {
    pub min: u16,
    pub default: u16,
    /// The port a new server gets instead when it only runs in the cloud, where nothing else holds one.
    pub cloud: Option<u16>,
}

pub(super) const PORTS: PortLimits = PortLimits { min: MIN_PORT, default: DEFAULT_PORT, cloud: None };

/// Bounds of the minutes without players before a server stops; 0 never stops it.
#[model]
pub struct IdleLimits {
    pub max: u32,
    pub default: u32,
}

pub(super) const IDLE: IdleLimits = IdleLimits { max: MAX_IDLE_AFTER, default: DEFAULT_IDLE_AFTER };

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
    /// What starting each of them would do, in the same order.
    hints: Vec<StartHint>,
    /// The connected machines they can run on, and who holds their memory.
    rooms: Vec<MachineRoom>,
    total: u64,
    page: u64,
    pages: u64,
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
    safety: SafetyPanel,
    crashes: CrashPanel,
    /// The server's name in a DNS zone; `None` when domains are off on this instance.
    domain: Option<DomainPanel>,
    /// Who holds the machine's memory, what a start would do, and the server's limit.
    room: RoomPanel,
    /// The modpack the server was made from.
    pack: Option<ServerPackView>,
    /// Whether the viewer may give the server another modpack.
    takes_packs: bool,
}

impl ServerDetailPage {
    pub(crate) fn takes_packs(&self) -> bool {
        self.takes_packs
    }
}

#[model]
#[derive(Default)]
struct ListFilter {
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
    let (hints, rooms) = room_of(&ctx, &actor, &servers).await?;
    Ok(ServersPage { viewer: actor.user, servers, hints, rooms, total, page, pages })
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
    let takes_packs = settings && egg.as_ref().is_some_and(takes_packs);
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
    let cloud = if settings { plan(ctx, &server.owner_id, service.disk_gb(&server).await?).await? } else { None };
    let players = PlayersView::of(&server, fleet, &ctx.state::<Lifecycle>().idle);
    let bridge = BridgePanel::of(ctx, &server).await?;
    let ondemand = &ctx.state::<Lifecycle>().ondemand;
    let machine = MachineKind::of(&server, fleet).await?;
    let on_demand = OnDemandPanel {
        policy: ondemand.policy(&server).await?,
        has_backup_target: ondemand.backup_outlives(&server).await?,
        machine,
        activity: ondemand.activity(&server.id),
        moving: crate::moves::presentation::moving(ctx, &server).await?,
        reclaimed_at: fleet.reclaimed_at(server.machine_id.as_deref()).await?,
    };
    let safety = SafetyPanel::of(ctx, &server, settings).await?;
    let domain = domain_panel(ctx, &server).await;
    let named = domain.as_ref().and_then(|panel| panel.connect.clone());
    let address = named.or_else(|| bridge.address.as_ref().and_then(PublicAddress::joined));
    let domain = domain.filter(|_| settings);
    let up = run.as_ref().is_some_and(ServerRun::is_up);
    let room = RoomPanel::of(ctx, &actor, &server, up).await?;
    let pack = ServerPackView::of(ctx, &server, settings).await?;
    let crashes = CrashPanel::of(ctx, &server, run.as_ref(), &capabilities).await?;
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
        safety,
        crashes,
        domain,
        room,
        pack,
        takes_packs,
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
