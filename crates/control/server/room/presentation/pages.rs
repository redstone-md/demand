//! Loaders of the limit pages: the list, the form for a new one, and one limit's settings.

use std::collections::HashMap;

use voltrs::prelude::*;

use super::limit::LimitView;
use crate::access::presentation::owners::{OwnerChoice, OwnerNames, owner_choices, owner_for};
use crate::app::page_query;
use crate::auth::domain::User;
use crate::auth::presentation::guards::{current_actor, signed_in};
use crate::room::Room;
use crate::room::application::{MANAGE, MAX_RUNNING, SERVER_FIELD};
use crate::servers::Servers;

pub(super) const LIMITS: &str = "/machines/limits";

#[model]
struct LimitsPage {
    viewer: User,
    limits: Vec<LimitView>,
}

/// A server of the owner in the limit form.
#[model]
struct ServerChoice {
    /// The form field name, `server.<id>`.
    field: String,
    name: String,
    game: String,
    /// Another limit it is under; it has to leave that one first.
    limit: Option<String>,
}

/// What the limit form offers.
#[model]
struct LimitOptions {
    max_running: u32,
    servers: Vec<ServerChoice>,
}

#[model]
struct NewLimitPage {
    viewer: User,
    owner: String,
    owners: Vec<OwnerChoice>,
    options: LimitOptions,
}

#[model]
struct LimitPage {
    viewer: User,
    limit: LimitView,
    options: LimitOptions,
}

#[loader("/machines/limits", guard = signed_in)]
async fn list(ctx: Ctx) -> Result<LimitsPage> {
    let actor = current_actor(&ctx)?;
    let mut names = OwnerNames::default();
    let mut limits = Vec::new();
    for limit in ctx.state::<Room>().service.list(&actor).await? {
        limits.push(LimitView::of(&ctx, &actor, &mut names, limit).await?);
    }
    Ok(LimitsPage { viewer: actor.user, limits })
}

#[loader("/machines/limits/new", guard = signed_in)]
async fn new(ctx: Ctx) -> Result<NewLimitPage> {
    let actor = current_actor(&ctx)?;
    let owner = owner_for(&ctx, &actor, page_query(&ctx, "owner").as_deref(), MANAGE).await?;
    let options = options(&ctx, &owner.id, None).await?;
    let owners = owner_choices(&ctx, &actor, MANAGE).await?;
    Ok(NewLimitPage { viewer: actor.user, owner: owner.id, owners, options })
}

#[loader("/machines/limits/[id]", guard = signed_in)]
async fn detail(ctx: Ctx) -> Result<LimitPage> {
    let actor = current_actor(&ctx)?;
    let id = ctx.param("id").unwrap_or_default().to_owned();
    let limit = ctx.state::<Room>().service.manageable(&actor, &id).await?;
    let options = options(&ctx, &limit.owner_id, Some(&limit.id)).await?;
    let limit = LimitView::of(&ctx, &actor, &mut OwnerNames::default(), limit).await?;
    Ok(LimitPage { viewer: actor.user, limit, options })
}

/// The owner's servers, as the form of limit `current` offers them.
async fn options(ctx: &Ctx, owner_id: &str, current: Option<&str>) -> Result<LimitOptions> {
    let service = &ctx.state::<Room>().service;
    let mut taken = HashMap::new();
    for limit in service.owned_by(owner_id).await?.into_iter().filter(|limit| current != Some(&limit.id)) {
        for id in service.server_ids(&limit.id).await? {
            taken.insert(id, limit.name.clone());
        }
    }
    let owned = ctx.state::<Servers>().service.owned_by(owner_id).await?;
    let mut servers: Vec<ServerChoice> = owned
        .into_iter()
        .map(|server| ServerChoice {
            field: format!("{SERVER_FIELD}{}", server.id),
            limit: taken.remove(&server.id),
            game: server.egg_name,
            name: server.name,
        })
        .collect();
    servers.sort_by_key(|server| server.name.to_lowercase());
    Ok(LimitOptions { max_running: MAX_RUNNING, servers })
}
