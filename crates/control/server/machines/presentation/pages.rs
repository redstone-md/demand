//! Loaders of the machine pages.

use voltrs::prelude::*;

use super::view::{MachineView, TokenView};
use crate::auth::domain::User;
use crate::auth::presentation::guards::{current_user, signed_in};
use crate::machines::Machines;
use crate::machines::application::TOKEN_TTL_SECONDS;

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
}

#[loader("/machines", guard = signed_in)]
async fn list(ctx: Ctx) -> Result<MachinesPage> {
    let viewer = current_user(&ctx)?;
    let service = &ctx.state::<Machines>().service;
    let machines = service.list(&viewer).await?.into_iter().map(MachineView::from).collect();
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
    let machine = ctx.state::<Machines>().service.visible(&viewer, &id).await?.into();
    Ok(MachinePage { viewer, machine })
}
