//! Actions of the server pages: create, save settings and delete. Owners and admins act on a server.

use std::collections::BTreeMap;

use voltrs::prelude::*;

use crate::app::Notice;
use crate::auth::presentation::guards::{current_user, signed_in};
use crate::games::Games;
use crate::servers::Servers;
use crate::servers::application::ServerDraft;

/// The create form. Fields are text because flattened fields skip the form decoder's coercion.
#[model]
pub struct CreateServer {
    pub egg: String,
    pub name: String,
    #[serde(default)]
    pub image: String,
    pub memory: String,
    /// Egg variables, as `var.<ENV>` fields.
    #[serde(flatten)]
    pub fields: BTreeMap<String, String>,
}

#[model]
pub struct UpdateServer {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub image: String,
    pub memory: String,
    #[serde(flatten)]
    pub fields: BTreeMap<String, String>,
}

#[model]
pub struct DeleteServer {
    pub id: String,
}

#[action(guard = signed_in)]
async fn create_server(ctx: Ctx, input: CreateServer) -> Result<()> {
    let owner = current_user(&ctx)?;
    let egg = ctx.state::<Games>().catalog.egg(&input.egg).await?.ok_or_else(Error::not_found)?;
    let draft = ServerDraft { name: input.name, image: input.image, memory: input.memory, fields: input.fields };
    let server = ctx.state::<Servers>().service.create(&owner, &egg, draft).await?;
    ctx.revalidate_path("/servers");
    Err(redirect(format!("/servers/{}", server.id)))
}

#[action(guard = signed_in)]
async fn update_server(ctx: Ctx, input: UpdateServer) -> Result<Notice> {
    let service = &ctx.state::<Servers>().service;
    let server = service.visible(&current_user(&ctx)?, &input.id).await?;
    let egg = ctx.state::<Games>().catalog.egg(&server.egg_id).await?;
    let draft = ServerDraft { name: input.name, image: input.image, memory: input.memory, fields: input.fields };
    let server = service.update(server, egg.as_ref(), draft).await?;
    ctx.revalidate_path("/servers");
    ctx.revalidate_path(&format!("/servers/{}", server.id));
    Ok(Notice { message: "Saved.".into() })
}

#[action(guard = signed_in)]
async fn delete_server(ctx: Ctx, input: DeleteServer) -> Result<()> {
    let service = &ctx.state::<Servers>().service;
    let server = service.visible(&current_user(&ctx)?, &input.id).await?;
    service.delete(&server).await?;
    ctx.revalidate_path("/servers");
    Err(redirect("/servers"))
}
