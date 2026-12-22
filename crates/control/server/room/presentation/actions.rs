//! Actions of the limit pages: create, change and delete a limit. Starting servers is `power_server`, as
//! everywhere.

use std::collections::BTreeMap;

use voltrs::prelude::*;

use super::pages::LIMITS;
use crate::access::presentation::owners::owner_for;
use crate::app::Notice;
use crate::auth::presentation::guards::{current_actor, signed_in};
use crate::room::Room;
use crate::room::application::{LimitDraft, MANAGE};

#[model]
pub struct CreateLimit {
    /// The account the limit goes to; empty for the viewer's own.
    #[serde(default)]
    pub owner: String,
    pub name: String,
    pub max_running: String,
    /// `on` when members may put empty servers to sleep they have no power over.
    #[serde(default)]
    pub open_swap: String,
    /// `server.<id>` fields, `on` for the servers under the limit.
    #[serde(flatten)]
    pub fields: BTreeMap<String, String>,
}

#[model]
pub struct UpdateLimit {
    pub id: String,
    pub name: String,
    pub max_running: String,
    #[serde(default)]
    pub open_swap: String,
    #[serde(flatten)]
    pub fields: BTreeMap<String, String>,
}

#[model]
pub struct DeleteLimit {
    pub id: String,
}

#[action(guard = signed_in)]
async fn create_limit(ctx: Ctx, input: CreateLimit) -> Result<()> {
    let owner = owner_for(&ctx, &current_actor(&ctx)?, Some(&input.owner), MANAGE).await?;
    let draft = LimitDraft {
        name: input.name,
        max_running: input.max_running,
        open_swap: input.open_swap == "on",
        fields: input.fields,
    };
    ctx.state::<Room>().service.create(&owner.id, draft).await?;
    ctx.revalidate_path(LIMITS);
    Err(redirect(LIMITS))
}

#[action(guard = signed_in)]
async fn update_limit(ctx: Ctx, input: UpdateLimit) -> Result<Notice> {
    let service = &ctx.state::<Room>().service;
    let limit = service.manageable(&current_actor(&ctx)?, &input.id).await?;
    let draft = LimitDraft {
        name: input.name,
        max_running: input.max_running,
        open_swap: input.open_swap == "on",
        fields: input.fields,
    };
    let limit = service.update(limit, draft).await?;
    ctx.revalidate_path(LIMITS);
    ctx.revalidate_path(&format!("{LIMITS}/{}", limit.id));
    Ok(Notice { message: "Saved.".into() })
}

#[action(guard = signed_in)]
async fn delete_limit(ctx: Ctx, input: DeleteLimit) -> Result<()> {
    let service = &ctx.state::<Room>().service;
    let limit = service.manageable(&current_actor(&ctx)?, &input.id).await?;
    service.delete(&limit).await?;
    ctx.revalidate_path(LIMITS);
    Err(redirect(LIMITS))
}
