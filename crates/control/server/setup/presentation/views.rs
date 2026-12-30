//! What the setup pages receive, read from the modules the wizard sets up.

use voltrs::prelude::*;

use crate::access::Access;
use crate::access::domain::Actor;
use crate::art::domain::ArtView;
use crate::auth::domain::User;
use crate::auth::presentation::guards::current_user;
use crate::clouds::Clouds;
use crate::clouds::presentation::pages::{CloudChoice, cloud_choices};
use crate::clouds::presentation::plan::{CloudPlan, plan};
use crate::clouds::presentation::view::AccountView;
use crate::curseforge::CurseForge;
use crate::domains::Domains;
use crate::domains::presentation::views::ZoneView;
use crate::games::Games;
use crate::games::domain::{EditionKind, GameEntry};
use crate::machines::Machines;
use crate::machines::domain::{AUTO_DISK_GB, RunPhase};
use crate::machines::presentation::view::MachineView;
use crate::servers::Servers;
use crate::servers::domain::Server;
use crate::servers::presentation::forms::EggForm;
use crate::servers::presentation::new_server::new_form;
use crate::servers::presentation::pages::{LIMITS, MemoryLimits};
use crate::servers::presentation::view::ServerView;
use crate::setup::Setup;
use crate::setup::domain::SetupStep;
use crate::storage::Storage;
use crate::storage::application::{BackupServer, DriveOption, PolicyDraft};
use crate::storage::presentation::views::TargetView;

/// Everything the steps after the account show; each step saves through its own module.
#[model]
pub struct WizardView {
    pub viewer: User,
    pub step: SetupStep,
    pub machines: Vec<MachineView>,
    /// A machine was given a token and has not joined yet.
    pub joining: bool,
    pub clouds: Vec<CloudChoice>,
    pub cloud_accounts: Vec<AccountView>,
    /// What a cloud machine for the first server would cost; `None` without a cloud account.
    pub cloud: Option<CloudPlan>,
    pub targets: Vec<TargetView>,
    pub drives: Vec<DriveOption>,
    pub zones: Vec<ZoneView>,
    /// Modpacks and maps of CurseForge can be installed.
    pub curseforge: bool,
    pub games: Vec<GameChoice>,
    /// The newest server, once there is one.
    pub server: Option<FirstServer>,
}

/// A game to pick, with the one or two of its programs that fit most people.
#[model]
pub struct GameChoice {
    pub id: String,
    pub name: String,
    pub art: ArtView,
    /// The egg for players with an unchanged game.
    pub egg: String,
    /// The egg for players with mods, when the game has a separate one.
    pub modded: Option<String>,
}

#[model]
pub struct FirstServer {
    pub id: String,
    pub name: String,
    pub game: String,
    pub art: ArtView,
    /// What friends type to join; `None` while the machine is unknown.
    pub address: Option<String>,
    /// It is saved to a storage after every stop.
    pub protected: bool,
    pub phase: Option<RunPhase>,
}

/// The questions about one game.
#[model]
pub struct FirstServerForm {
    pub egg: EggForm,
    pub memory: MemoryLimits,
    pub port: u16,
}

/// The first things to do after the wizard.
#[model]
pub struct ChecklistView {
    pub machine: bool,
    pub backups: bool,
    pub server: bool,
    pub invited: bool,
}

pub async fn wizard(ctx: &Ctx, actor: Actor, step: SetupStep) -> Result<WizardView> {
    let owner = actor.id().to_owned();
    let machines = &ctx.state::<Machines>().service;
    let (targets, drives) = match &ctx.state::<Storage>().service {
        Some(storage) => (storage.targets(&owner).await?, storage.drive_options()),
        None => (Vec::new(), Vec::new()),
    };
    let zones = match ctx.state::<Domains>().service() {
        Ok(domains) => domains.zones(&owner).await?.into_iter().map(ZoneView::from).collect(),
        Err(_) => Vec::new(),
    };
    let (clouds, accounts) = match &ctx.state::<Clouds>().service {
        Some(clouds) => (cloud_choices(), clouds.accounts(&actor).await?),
        None => (Vec::new(), Vec::new()),
    };
    let games = ctx.state::<Games>().catalog.games("", 1).await?.games;
    let server = match newest(ctx, &owner).await? {
        Some(server) => Some(first_server(ctx, &server).await?),
        None => None,
    };
    Ok(WizardView {
        step,
        machines: machines.owned_by(&owner).await?.into_iter().map(MachineView::from).collect(),
        joining: !machines.pending(&actor).await?.is_empty(),
        clouds,
        cloud: if accounts.is_empty() { None } else { plan(ctx, &owner, AUTO_DISK_GB).await? },
        cloud_accounts: accounts.into_iter().map(AccountView::from).collect(),
        targets: targets.into_iter().map(TargetView::from).collect(),
        drives,
        zones,
        curseforge: ctx.state::<CurseForge>().service.ready().await?,
        games: games.into_iter().filter_map(GameChoice::of).collect(),
        server,
        viewer: actor.user,
    })
}

impl GameChoice {
    /// Plugins count as unchanged: players join with the game as it is, and a server with them runs smoother.
    fn of(game: GameEntry) -> Option<Self> {
        let first = |kinds: &[EditionKind]| {
            kinds.iter().find_map(|kind| game.editions.iter().find(|edition| edition.kind == *kind))
        };
        // Only Minecraft has servers with plugins that are the better plain choice.
        let plain = match game.id.as_str() {
            "minecraft" => first(&[EditionKind::Plugins, EditionKind::Vanilla]),
            _ => first(&[EditionKind::Vanilla]),
        };
        let plain = plain.or(game.editions.first())?.egg.id.clone();
        let modded = first(&[EditionKind::Mods, EditionKind::Plugins]).map(|edition| edition.egg.id.clone());
        let modded = modded.filter(|modded| game.family && *modded != plain);
        Some(Self { egg: plain, modded, id: game.id, name: game.name, art: game.art })
    }
}

pub async fn first_server_form(ctx: &Ctx, actor: &Actor, egg: &str) -> Result<FirstServerForm> {
    let (egg, ports) = new_form(ctx, actor.id(), egg).await?;
    Ok(FirstServerForm { egg, memory: LIMITS, port: ports.default })
}

/// Backs the first server up to the storage chosen a step before, unless its owner has set that already.
pub async fn protect(ctx: &Ctx) -> Result<()> {
    let owner = current_user(ctx)?.id;
    let (Some(storage), Some(server)) = (&ctx.state::<Storage>().service, newest(ctx, &owner).await?) else {
        return Ok(());
    };
    if storage.policy(&server.id).await?.is_some() {
        return Ok(());
    }
    let Some(target) = storage.targets(&owner).await?.into_iter().next() else { return Ok(()) };
    let server = BackupServer { id: server.id, owner_id: server.owner_id, machine_id: server.machine_id };
    let draft = PolicyDraft { target_id: target.id, keep_snapshots: String::new(), after_stop: true };
    storage.save_policy(&server, draft).await.map(|_| ())
}

/// The list of first things to do for `actor`; `None` for anyone who did not set the instance up or closed it.
pub async fn checklist(ctx: &Ctx, actor: &Actor) -> Result<Option<ChecklistView>> {
    if !ctx.state::<Setup>().service.shows_checklist(actor.id()).await? {
        return Ok(None);
    }
    let owner = actor.id();
    let backups = match &ctx.state::<Storage>().service {
        Some(storage) => !storage.targets(owner).await?.is_empty(),
        None => false,
    };
    let clouds = match &ctx.state::<Clouds>().service {
        Some(clouds) => !clouds.accounts(actor).await?.is_empty(),
        None => false,
    };
    let access = &ctx.state::<Access>().service;
    let invited = !access.pending(owner).await?.is_empty() || !access.team(actor, owner).await?.is_empty();
    let list = ChecklistView {
        machine: clouds || !ctx.state::<Machines>().service.owned_by(owner).await?.is_empty(),
        backups,
        server: newest(ctx, owner).await?.is_some(),
        invited,
    };
    let done = list.machine && list.backups && list.server && list.invited;
    Ok((!done).then_some(list))
}

async fn newest(ctx: &Ctx, owner_id: &str) -> Result<Option<Server>> {
    let servers = ctx.state::<Servers>().service.owned_by(owner_id).await?;
    Ok(servers.into_iter().max_by_key(|server| server.created_at))
}

async fn first_server(ctx: &Ctx, server: &Server) -> Result<FirstServer> {
    let machines = &ctx.state::<Machines>().service;
    let address = ctx.state::<Servers>().service.public_address(server, machines).await?;
    let art = ctx.state::<crate::art::Art>().service.view(ServerView::art_subject(server)).await?;
    let protected = match &ctx.state::<Storage>().service {
        Some(storage) => storage.has_target(&server.id).await?,
        None => false,
    };
    let phase = ctx.state::<Servers>().service.run(server, machines).await?.map(|run| run.phase);
    Ok(FirstServer {
        id: server.id.clone(),
        name: server.name.clone(),
        game: crate::games::domain::Edition::title(&server.egg_name),
        art,
        address: address.and_then(|address| address.joined()),
        protected,
        phase,
    })
}
