//! Actions of the server pages: create, save general and game settings, delete. Owners and admins act on a server.

use std::collections::BTreeMap;

use demand_eggs::Egg;

use voltrs::prelude::*;

use crate::app::Notice;
use crate::auth::presentation::guards::{current_user, signed_in};
use crate::games::Games;
use crate::servers::Servers;
use crate::servers::application::{GeneralDraft, ServerDraft};
use crate::servers::domain::Server;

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

/// The general settings form.
#[model]
pub struct UpdateServer {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub image: String,
    pub memory: String,
}

/// The game settings form: the egg variables, as `var.<ENV>` fields.
#[model]
pub struct UpdateServerVariables {
    pub id: String,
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
    let general = GeneralDraft { name: input.name, image: input.image, memory: input.memory };
    let draft = ServerDraft { general, fields: input.fields };
    let server = ctx.state::<Servers>().service.create(&owner, &egg, draft).await?;
    ctx.revalidate_path("/servers");
    Err(redirect(format!("/servers/{}", server.id)))
}

#[action(guard = signed_in)]
async fn update_server(ctx: Ctx, input: UpdateServer) -> Result<Notice> {
    let (server, egg) = editable(&ctx, &input.id).await?;
    let draft = GeneralDraft { name: input.name, image: input.image, memory: input.memory };
    let server = ctx.state::<Servers>().service.update_general(server, egg.as_ref(), draft).await?;
    saved(&ctx, &server)
}

#[action(guard = signed_in)]
async fn update_server_variables(ctx: Ctx, input: UpdateServerVariables) -> Result<Notice> {
    let (server, egg) = editable(&ctx, &input.id).await?;
    let server = ctx.state::<Servers>().service.update_variables(server, egg.as_ref(), &input.fields).await?;
    saved(&ctx, &server)
}

#[action(guard = signed_in)]
async fn delete_server(ctx: Ctx, input: DeleteServer) -> Result<()> {
    let service = &ctx.state::<Servers>().service;
    let server = service.visible(&current_user(&ctx)?, &input.id).await?;
    service.delete(&server).await?;
    ctx.revalidate_path("/servers");
    Err(redirect("/servers"))
}

/// The server `id` if the viewer may change it, with its egg when the catalogue still has it.
async fn editable(ctx: &Ctx, id: &str) -> Result<(Server, Option<Egg>)> {
    let server = ctx.state::<Servers>().service.visible(&current_user(ctx)?, id).await?;
    let egg = ctx.state::<Games>().catalog.egg(&server.egg_id).await?;
    Ok((server, egg))
}

fn saved(ctx: &Ctx, server: &Server) -> Result<Notice> {
    ctx.revalidate_path("/servers");
    for tab in ["", "/settings", "/game"] {
        ctx.revalidate_path(&format!("/servers/{}{tab}", server.id));
    }
    Ok(Notice { message: "Saved.".into() })
}
