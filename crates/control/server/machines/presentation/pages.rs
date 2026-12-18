//! Loaders of the machine pages.

use voltrs::prelude::*;

use super::view::{MachineView, TokenView};
use crate::app::{now, page_query};
use crate::auth::domain::User;
use crate::auth::presentation::guards::{current_user, signed_in};
use crate::bridges::Bridges;
use crate::clouds::Clouds;
use crate::clouds::presentation::view::CloudMachineView;
use crate::machines::Machines;
use crate::machines::application::{HistoryRange, TOKEN_TTL_SECONDS};
use crate::machines::domain::HistoryPoint;

#[model]
struct MachinesPage {
    viewer: User,
    machines: Vec<MachineView>,
    tokens: Vec<TokenView>,
}

#[model]
struct AddMachinePage {
    viewer: User,
    /// How long a token works, in minutes.
    token_minutes: i64,
}

#[model]
struct MachinePage {
    viewer: User,
    machine: MachineView,
    /// The span `history` covers, from `?range=`.
    range: HistoryRange,
    history: Vec<HistoryPoint>,
    /// The cloud instance behind the machine, if Demand created it in a cloud.
    cloud: Option<CloudMachineView>,
}

#[loader("/machines", guard = signed_in)]
async fn list(ctx: Ctx) -> Result<MachinesPage> {
    let viewer = current_user(&ctx)?;
    let service = &ctx.state::<Machines>().service;
    let mut machines: Vec<MachineView> = service.list(&viewer).await?.into_iter().map(MachineView::from).collect();
    for machine in &mut machines {
        machine.bridge_for = bridge_count(&ctx, &machine.id).await?;
    }
    let tokens = service.pending(&viewer).await?.into_iter().map(TokenView::from).collect();
    Ok(MachinesPage { viewer, machines, tokens })
}

#[loader("/machines/new", guard = signed_in)]
async fn add(ctx: Ctx) -> Result<AddMachinePage> {
    Ok(AddMachinePage { viewer: current_user(&ctx)?, token_minutes: TOKEN_TTL_SECONDS / 60 })
}

#[loader("/machines/[id]", guard = signed_in)]
async fn detail(ctx: Ctx) -> Result<MachinePage> {
    let viewer = current_user(&ctx)?;
    let id = ctx.param("id").unwrap_or_default().to_owned();
    let service = &ctx.state::<Machines>().service;
    let mut machine: MachineView = service.visible(&viewer, &id).await?.into();
    machine.bridge_for = bridge_count(&ctx, &machine.id).await?;
    let range = HistoryRange::parse(page_query(&ctx, "range").as_deref());
    let history = service.history().read(&machine.id, range, now()).await?;
    let cloud = match &ctx.state::<Clouds>().service {
        Some(clouds) => match clouds.machine(&viewer, &machine.id).await? {
            Some((cloud, account)) => {
                let status = clouds.status(&cloud, &account).await;
                Some(CloudMachineView::new(cloud, Some(&account), status, true))
            }
            None => None,
        },
        None => None,
    };
    Ok(MachinePage { viewer, machine, range, history, cloud })
}

/// How many servers machine `id` is the bridge of.
async fn bridge_count(ctx: &Ctx, id: &str) -> Result<u32> {
    let count = ctx.state::<Bridges>().service.count_on(id).await?;
    Ok(u32::try_from(count).unwrap_or(u32::MAX))
}
