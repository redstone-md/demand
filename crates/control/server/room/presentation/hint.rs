//! What starting a server does to others, for the pages that show its Start button.

use voltrs::prelude::*;

use super::machine::MachineRoom;
use crate::access::domain::{Actor, Capability};
use crate::auth::presentation::guards::current_actor;
use crate::room::Room;
use crate::room::application::{MANAGE, Starter};
use crate::room::domain::{Decision, Holder, Plan, Reason, SwapStage};
use crate::servers::Servers;
use crate::servers::domain::Server;

/// What pressing Start on a server does now.
#[model]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum StartPreview {
    Free,
    /// These servers go to sleep first.
    Swap {
        stops: Vec<Holder>,
    },
    Refused {
        reason: Reason,
        holders: Vec<Holder>,
    },
}

impl From<Plan> for StartPreview {
    fn from(plan: Plan) -> Self {
        match plan.decision {
            Decision::Admit => Self::Free,
            Decision::Refuse(refusal) => Self::Refused { reason: refusal.reason, holders: refusal.holders },
            Decision::Swap(ids) => Self::Swap {
                stops: plan.running.iter().filter(|other| ids.contains(&other.id)).map(Holder::of).collect(),
            },
        }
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

/// The server another one went to sleep for.
#[model]
pub struct SleptFor {
    /// `None` when the viewer may not see it.
    pub name: Option<String>,
}

/// What a start of one server means for the others, and what others meant for it.
#[model]
pub struct StartHint {
    pub server_id: String,
    pub start: StartPreview,
    pub swap: Option<SwapView>,
    pub slept_for: Option<SleptFor>,
}

impl StartHint {
    /// `up` when the server runs or is on its way, so that nothing has to be worked out for a start.
    pub async fn of(ctx: &Ctx, actor: &Actor, server: &Server, up: bool) -> Result<Self> {
        let service = &ctx.state::<Room>().service;
        let start = match up {
            true => StartPreview::Free,
            false => service.plan(server, starter(actor)).await?.into(),
        };
        let swap = match service.swap(&server.id) {
            Some(swap) => Some(SwapView {
                stage: swap.stage,
                stopping: visible_names(ctx, &swap.stopping).await?,
                error: swap.error,
            }),
            None => None,
        };
        let slept_for = match service.slept_for(&server.id).filter(|_| !up) {
            Some(id) => Some(SleptFor { name: visible_names(ctx, &[id]).await?.pop() }),
            None => None,
        };
        Ok(Self { server_id: server.id.clone(), start, swap, slept_for })
    }
}

/// A server's limit as its own page names it.
#[model]
pub struct LimitPlaces {
    pub id: String,
    pub name: String,
    pub max_running: u32,
    pub running: u32,
    /// Whether the viewer may change the limit.
    pub manage: bool,
}

/// Everything about room on a server's page.
#[model]
pub struct RoomPanel {
    pub hint: StartHint,
    /// Who holds the memory of the server's machine; `None` without a machine that is connected.
    pub machine: Option<MachineRoom>,
    pub limit: Option<LimitPlaces>,
}

impl RoomPanel {
    pub async fn of(ctx: &Ctx, actor: &Actor, server: &Server, up: bool) -> Result<Self> {
        let service = &ctx.state::<Room>().service;
        let limit = match service.of_server(&server.id).await? {
            Some(limit) => Some(LimitPlaces {
                running: count(service.running_under(&limit.id, starter(actor)).await?.len()),
                manage: actor.can(&limit.owner_id, MANAGE, None),
                id: limit.id,
                name: limit.name,
                max_running: limit.max_running,
            }),
            None => None,
        };
        let machine = match server.machine_id.as_deref() {
            Some(id) => MachineRoom::of(ctx, actor, id).await?,
            None => None,
        };
        Ok(Self { hint: StartHint::of(ctx, actor, server, up).await?, machine, limit })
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

/// The viewer as the one who starts servers.
pub fn starter(actor: &Actor) -> Starter {
    Starter { name: actor.user.name.clone(), actor: Some(actor.clone()), create_machine: false, restart: None }
}

pub fn count(length: usize) -> u32 {
    u32::try_from(length).unwrap_or(u32::MAX)
}
