//! A library as pages show it: its places, its servers, and what starting each would do.

use voltrs::prelude::*;

use crate::access::domain::{Actor, Capability};
use crate::access::presentation::owners::OwnerNames;
use crate::art::Art;
use crate::auth::presentation::guards::current_actor;
use crate::libraries::Libraries;
use crate::libraries::application::{MANAGE, Places, Starter};
use crate::libraries::domain::{Decision, Holder, Library, Reason, SwapStage};
use crate::machines::Machines;
use crate::servers::Servers;
use crate::servers::domain::Server;
use crate::servers::presentation::list::server_view;
use crate::servers::presentation::view::ServerView;

/// What pressing Start on a server of the library does now.
#[model]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum StartPreview {
    Free,
    /// These servers stop first.
    Swap {
        stops: Vec<Holder>,
    },
    Refused {
        reason: Reason,
        holders: Vec<Holder>,
    },
}

impl StartPreview {
    async fn of(places: &Places, server: &Server) -> Result<Self> {
        Ok(match places.preview(server).await? {
            Decision::Admit => Self::Free,
            Decision::Refuse(refusal) => Self::Refused { reason: refusal.reason, holders: refusal.holders },
            Decision::Swap(ids) => {
                let stops = places.occupants.iter().filter(|other| ids.contains(&other.id)).map(Holder::of).collect();
                Self::Swap { stops }
            }
        })
    }
}

/// A start waiting for other servers to stop, or why the last one failed.
#[model]
pub struct SwapView {
    pub stage: SwapStage,
    /// Names of the servers making room the viewer may see.
    pub stopping: Vec<String>,
    pub error: Option<String>,
}

impl SwapView {
    async fn of(ctx: &Ctx, server_id: &str) -> Result<Option<Self>> {
        let Some(swap) = ctx.state::<Libraries>().service.swap(server_id) else { return Ok(None) };
        let stopping = visible_names(ctx, &swap.stopping).await?;
        Ok(Some(Self { stage: swap.stage, stopping, error: swap.error }))
    }
}

/// Names of those of `ids` the viewer may see.
pub async fn visible_names(ctx: &Ctx, ids: &[String]) -> Result<Vec<String>> {
    let actor = current_actor(ctx)?;
    let mut names = Vec::new();
    for id in ids {
        let server = ctx.state::<Servers>().service.find(id).await?;
        let seen = |server: &Server| actor.can(&server.owner_id, Capability::ServerView, Some(&server.id));
        names.extend(server.filter(seen).map(|server| server.name));
    }
    Ok(names)
}

fn starter(actor: &Actor) -> Starter {
    Starter { name: actor.user.name.clone(), actor: Some(actor.clone()), create_machine: false, restart: None }
}

fn count(length: usize) -> u32 {
    u32::try_from(length).unwrap_or(u32::MAX)
}

/// The library of a server, on the server's own pages.
#[model]
pub struct LibraryPanel {
    pub id: String,
    pub name: String,
    pub max_running: u32,
    pub running: u32,
    pub start: StartPreview,
    pub swap: Option<SwapView>,
}

impl LibraryPanel {
    pub async fn of(ctx: &Ctx, actor: &Actor, server: &Server) -> Result<Option<Self>> {
        let service = &ctx.state::<Libraries>().service;
        let Some(library) = service.of_server(&server.id).await? else { return Ok(None) };
        let places = service.places(library, starter(actor)).await?;
        Ok(Some(Self {
            id: places.library.id.clone(),
            name: places.library.name.clone(),
            max_running: places.library.max_running,
            running: count(places.occupants.len()),
            start: StartPreview::of(&places, server).await?,
            swap: SwapView::of(ctx, &server.id).await?,
        }))
    }
}

#[model]
pub struct LibraryServer {
    pub server: ServerView,
    pub start: StartPreview,
    pub swap: Option<SwapView>,
}

#[model]
pub struct LibraryMachine {
    pub id: String,
    pub name: String,
    pub online: bool,
}

/// A library with the servers the viewer may see.
#[model]
pub struct LibraryView {
    pub id: String,
    pub name: String,
    pub max_running: u32,
    /// Servers holding a place now, those the viewer may not see included.
    pub running: u32,
    pub machine: Option<LibraryMachine>,
    pub open_swap: bool,
    pub servers: Vec<LibraryServer>,
    /// How many of its servers are not shared with the viewer.
    pub hidden: u32,
    /// The owner's name when it is not the viewer.
    pub owner: Option<String>,
    /// Whether the viewer may change or delete the library.
    pub manage: bool,
}

impl LibraryView {
    pub async fn of(ctx: &Ctx, actor: &Actor, names: &mut OwnerNames, library: Library) -> Result<Self> {
        let service = &ctx.state::<Libraries>().service;
        let ids = service.server_ids(&library.id).await?;
        let places = service.places(library, starter(actor)).await?;
        let mut servers = Vec::new();
        let mut hidden = 0;
        for id in &ids {
            let Some(server) = ctx.state::<Servers>().service.find(id).await? else { continue };
            if !actor.can(&server.owner_id, Capability::ServerView, Some(&server.id)) {
                hidden += 1;
                continue;
            }
            let start = StartPreview::of(&places, &server).await?;
            let swap = SwapView::of(ctx, id).await?;
            let art = ctx.state::<Art>().service.view(ServerView::art_subject(&server)).await?;
            servers.push(LibraryServer { server: server_view(ctx, actor, names, server, art).await?, start, swap });
        }
        servers.sort_by_key(|entry| entry.server.name.to_lowercase());
        let Places { library, occupants, .. } = places;
        let machines = &ctx.state::<Machines>().service;
        let machine = match &library.machine_id {
            Some(id) => machines.get(id).await?.map(|machine| LibraryMachine {
                online: machines.live().status(&machine.id).is_some(),
                id: machine.id,
                name: machine.name,
            }),
            None => None,
        };
        Ok(Self {
            running: count(occupants.len()),
            machine,
            servers,
            hidden,
            owner: names.of(ctx, actor, &library.owner_id).await?,
            manage: actor.can(&library.owner_id, MANAGE, None),
            id: library.id,
            name: library.name,
            max_running: library.max_running,
            open_swap: library.open_swap,
        })
    }
}
