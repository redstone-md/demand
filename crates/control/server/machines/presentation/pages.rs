//! Loaders of the machine pages.

use voltrs::prelude::*;

use super::view::{MachineView, TokenView};
use crate::access::domain::{Actor, Capability};
use crate::access::presentation::owners::{OwnerChoice, OwnerNames, owner_choices};
use crate::app::{now, page_query};
use crate::auth::domain::User;
use crate::auth::presentation::guards::{current_actor, signed_in};
use crate::bridges::Bridges;
use crate::bridges::presentation::entrance::EntranceView;
use crate::clouds::Clouds;
use crate::clouds::presentation::view::CloudMachineView;
use crate::machines::Machines;
use crate::machines::application::{HistoryRange, TOKEN_TTL_SECONDS};
use crate::machines::domain::{HistoryPoint, Machine};
use crate::room::presentation::machine::MachineRoom;

#[model]
struct MachinesPage {
    viewer: User,
    machines: Vec<MachineView>,
    tokens: Vec<TokenView>,
}

#[model]
struct AddMachinePage {
    viewer: User,
    /// Accounts the machine can be added to, the viewer's first.
    owners: Vec<OwnerChoice>,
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
    let actor = current_actor(&ctx)?;
    let service = &ctx.state::<Machines>().service;
    let mut names = OwnerNames::default();
    let mut machines = Vec::new();
    for state in service.list(&actor).await? {
        let owner = names.of(&ctx, &actor, &state.machine.owner_id).await?;
        let entrance = entrance(&ctx, &actor, &state.machine).await?;
        let mut machine = MachineView::from(state);
        machine.entrance = entrance;
        machine.bridge_for = bridge_count(&ctx, &machine.id).await?;
        machine.room = MachineRoom::of(&ctx, &actor, &machine.id).await?;
        machine.owner = owner;
        machines.push(machine);
    }
    let mut tokens = Vec::new();
    for token in service.pending(&actor).await? {
        let owner = names.of(&ctx, &actor, &token.owner_id).await?;
        tokens.push(TokenView { owner, ..TokenView::from(token) });
    }
    Ok(MachinesPage { viewer: actor.user, machines, tokens })
}

#[loader("/machines/new", guard = signed_in)]
async fn add(ctx: Ctx) -> Result<AddMachinePage> {
    let actor = current_actor(&ctx)?;
    let owners = owner_choices(&ctx, &actor, Capability::MachinesManage).await?;
    Ok(AddMachinePage { viewer: actor.user, owners, token_minutes: TOKEN_TTL_SECONDS / 60 })
}

#[loader("/machines/[id]", guard = signed_in)]
async fn detail(ctx: Ctx) -> Result<MachinePage> {
    let actor = current_actor(&ctx)?;
    let id = ctx.param("id").unwrap_or_default().to_owned();
    let service = &ctx.state::<Machines>().service;
    let state = service.authorize(&actor, &id).await?;
    let owner = OwnerNames::default().of(&ctx, &actor, &state.machine.owner_id).await?;
    let entrance = entrance(&ctx, &actor, &state.machine).await?;
    let mut machine = MachineView::from(state);
    machine.entrance = entrance;
    machine.owner = owner;
    machine.bridge_for = bridge_count(&ctx, &machine.id).await?;
    machine.room = MachineRoom::of(&ctx, &actor, &machine.id).await?;
    let range = HistoryRange::parse(page_query(&ctx, "range").as_deref());
    let history = service.history().read(&machine.id, range, now()).await?;
    let cloud = match &ctx.state::<Clouds>().service {
        Some(clouds) => match clouds.machine(&actor, &machine.id).await? {
            Some((cloud, account)) => {
                let status = clouds.status(&cloud, &account).await;
                Some(CloudMachineView::new(cloud, Some(&account), status, true))
            }
            None => None,
        },
        None => None,
    };
    Ok(MachinePage { viewer: actor.user, machine, range, history, cloud })
}

/// The machine as an entrance, for those who may set it.
async fn entrance(ctx: &Ctx, actor: &Actor, machine: &Machine) -> Result<Option<EntranceView>> {
    if !actor.can(&machine.owner_id, Capability::MachinesManage, None) {
        return Ok(None);
    }
    EntranceView::of(ctx, machine).await
}

/// How many servers machine `id` is the bridge of.
async fn bridge_count(ctx: &Ctx, id: &str) -> Result<u32> {
    let count = ctx.state::<Bridges>().service.count_on(id).await?;
    Ok(u32::try_from(count).unwrap_or(u32::MAX))
}
