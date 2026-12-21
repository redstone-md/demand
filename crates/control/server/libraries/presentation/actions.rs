//! Actions of the library pages: create, change and delete a library. Starting its servers is
//! `power_server`, as everywhere.

use std::collections::BTreeMap;

use voltrs::prelude::*;

use crate::access::presentation::owners::owner_for;
use crate::app::Notice;
use crate::auth::presentation::guards::{current_actor, signed_in};
use crate::libraries::Libraries;
use crate::libraries::application::{LibraryDraft, MANAGE};

#[model]
pub struct CreateLibrary {
    /// The account the library goes to; empty for the viewer's own.
    #[serde(default)]
    pub owner: String,
    pub name: String,
    pub max_running: String,
    /// The machine all its servers are on; empty for any.
    #[serde(default)]
    pub machine: String,
    /// `on` when members may stop idle servers they have no power over.
    #[serde(default)]
    pub open_swap: String,
    /// `server.<id>` fields, `on` for the servers in the library.
    #[serde(flatten)]
    pub fields: BTreeMap<String, String>,
}

#[model]
pub struct UpdateLibrary {
    pub id: String,
    pub name: String,
    pub max_running: String,
    #[serde(default)]
    pub machine: String,
    #[serde(default)]
    pub open_swap: String,
    #[serde(flatten)]
    pub fields: BTreeMap<String, String>,
}

#[model]
pub struct DeleteLibrary {
    pub id: String,
}

#[action(guard = signed_in)]
async fn create_library(ctx: Ctx, input: CreateLibrary) -> Result<()> {
    let owner = owner_for(&ctx, &current_actor(&ctx)?, Some(&input.owner), MANAGE).await?;
    let draft = LibraryDraft {
        name: input.name,
        max_running: input.max_running,
        machine: input.machine,
        open_swap: input.open_swap == "on",
        fields: input.fields,
    };
    let library = ctx.state::<Libraries>().service.create(&owner.id, draft).await?;
    ctx.revalidate_path("/libraries");
    Err(redirect(format!("/libraries/{}", library.id)))
}

#[action(guard = signed_in)]
async fn update_library(ctx: Ctx, input: UpdateLibrary) -> Result<Notice> {
    let service = &ctx.state::<Libraries>().service;
    let library = service.manageable(&current_actor(&ctx)?, &input.id).await?;
    let draft = LibraryDraft {
        name: input.name,
        max_running: input.max_running,
        machine: input.machine,
        open_swap: input.open_swap == "on",
        fields: input.fields,
    };
    let library = service.update(library, draft).await?;
    ctx.revalidate_path("/libraries");
    ctx.revalidate_path(&format!("/libraries/{}", library.id));
    ctx.revalidate_path(&format!("/libraries/{}/settings", library.id));
    Ok(Notice { message: "Saved.".into() })
}

#[action(guard = signed_in)]
async fn delete_library(ctx: Ctx, input: DeleteLibrary) -> Result<()> {
    let service = &ctx.state::<Libraries>().service;
    let library = service.manageable(&current_actor(&ctx)?, &input.id).await?;
    service.delete(&library).await?;
    ctx.revalidate_path("/libraries");
    Err(redirect("/libraries"))
}
