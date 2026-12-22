//! What the pages and actions of the moves module show and do.

mod actions;

use voltrs::prelude::*;

use crate::machines::Machines;
use crate::moves::Moves;
use crate::moves::domain::ServerCopy;
use crate::servers::domain::Server;
use crate::servers::presentation::view::MovingWorld;

/// A server's copies: what it can go on from when its machine is gone, and what a machine that was gone kept.
#[model]
pub struct SafetyPanel {
    /// The newest copy on another machine; `None` without one.
    pub copy: Option<CopyView>,
    /// The machine is off, and the owner has to agree before the server goes on from a copy.
    pub offer: Option<ResumeOffer>,
    /// Files that are newer than what the server went on from.
    pub asides: Vec<CopyView>,
    /// Another own machine is there to keep a copy.
    pub possible: bool,
    /// Minutes between copies while people play; 0 for none.
    pub copy_minutes: u32,
    /// It goes on from an older copy without asking.
    pub resume_alone: bool,
}

#[model]
pub struct CopyView {
    pub machine_id: String,
    pub machine: String,
    /// Unix milliseconds: when a copy was made, or when files set aside last changed.
    pub at: i64,
    pub bytes: u64,
    /// The machine is connected.
    pub online: bool,
}

#[model]
pub struct ResumeOffer {
    /// The machine that is off.
    pub gone: String,
    /// Where the server would start; `None` when it restores its latest backup, on any machine with room.
    pub onto: Option<String>,
    /// When the copy was made, Unix milliseconds; unknown for a backup.
    pub at: Option<i64>,
    /// Nothing changed after the copy.
    pub complete: bool,
}

impl SafetyPanel {
    /// `settings` tells whether the viewer may decide about the server's files.
    pub async fn of(ctx: &Ctx, server: &Server, settings: bool) -> Result<Self> {
        let service = &ctx.state::<Moves>().service;
        let home = service.home(&server.id).await?;
        let copy = match service.latest(&server.id).await? {
            Some(copy) => view(ctx, copy).await?,
            None => None,
        };
        let mut asides = Vec::new();
        if settings {
            for aside in service.asides(&server.id).await? {
                asides.extend(view(ctx, aside).await?);
            }
        }
        let offer = match service.offer(server).await? {
            Some(offer) => {
                let onto = match offer.copy.clone() {
                    Some(copy) => view(ctx, copy).await?.map(|copy| copy.machine),
                    None => None,
                };
                let at = offer.copy.as_ref().map(|copy| copy.taken_at);
                let complete = offer.copy.is_some_and(|copy| copy.complete(&home)) || (at.is_none() && offer.freely);
                // One that starts by itself needs no question.
                (!(server.auto_placed && offer.freely)).then_some(ResumeOffer { gone: offer.gone, onto, at, complete })
            }
            None => None,
        };
        let machines = ctx.state::<Machines>().service.placeable(&server.owner_id).await?;
        let possible = machines.iter().any(|state| server.machine_id.as_deref() != Some(state.machine.id.as_str()));
        Ok(Self { copy, offer, asides, possible, copy_minutes: home.copy_minutes, resume_alone: home.resume_alone })
    }
}

async fn view(ctx: &Ctx, copy: ServerCopy) -> Result<Option<CopyView>> {
    let machines = &ctx.state::<Machines>().service;
    let Some(machine) = machines.get(&copy.machine_id).await? else { return Ok(None) };
    Ok(Some(CopyView {
        online: machines.live().outbound(&machine.id).is_some(),
        machine_id: machine.id,
        machine: machine.name,
        at: copy.taken_at,
        bytes: copy.bytes,
    }))
}

/// The move of the server's world under way, if there is one.
pub async fn moving(ctx: &Ctx, server: &Server) -> Result<Option<MovingWorld>> {
    let Some(progress) = ctx.state::<Moves>().service.progress(&server.id) else { return Ok(None) };
    let machine = match server.machine_id.as_deref() {
        Some(id) => ctx.state::<Machines>().service.get(id).await?,
        None => None,
    };
    Ok(machine.map(|machine| MovingWorld { machine: machine.name, percent: progress.percent() }))
}
