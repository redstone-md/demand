//! Guards for loaders, actions and API routes: `#[loader("/x", guard = signed_in)]`.

use voltrs::prelude::*;

use super::SessionCookie;
use crate::access::Access;
use crate::access::domain::Actor;
use crate::auth::Auth;
use crate::auth::domain::{Role, Session, User};
use crate::connections::Connections;
use crate::connections::domain::Scope;

/// Lets the request through with a live session, or with an API token in `Authorization: Bearer`, and
/// attaches its user and actor (and the session, for a browser). The actor's grants are read on every request,
/// so a removed member loses access with their next click.
pub async fn signed_in(ctx: &Ctx) -> Result<()> {
    let (session, user) = match resolve(ctx).await? {
        Some((session, user)) => (Some(session), user),
        None => (None, bearer(ctx).await?.ok_or_else(|| Error::unauthorized("sign in to continue"))?),
    };
    let actor = ctx.state::<Access>().service.actor(user).await?;
    // The user carries the role the grants give, such as admin through an Owner grant.
    ctx.insert_extension(actor.user.clone());
    ctx.insert_extension(actor);
    if let Some(session) = session {
        ctx.insert_extension(session);
    }
    Ok(())
}

/// Like `signed_in`, but refuses tokens: for what only the person at the browser may do, such as making
/// tokens, changing the password or deleting the account.
pub async fn browser_session(ctx: &Ctx) -> Result<()> {
    signed_in(ctx).await?;
    current_session(ctx).map(|_| ()).map_err(|_| Error::forbidden("this needs a browser session, not an API token"))
}

/// The paths the token of a connected app opens: the MCP endpoint, and the page data its `read_page` tool reads
/// with the same token. Such a token was issued for MCP, where its access is checked for every tool, so it is
/// worth nothing at the panel's other addresses.
const APP_PATHS: [&str; 2] = ["/mcp", "/_volt/data"];

/// The user of the `Authorization` header: the owner of an API token or of a connected app. The app's access is
/// attached for the MCP endpoint to check.
async fn bearer(ctx: &Ctx) -> Result<Option<User>> {
    if let Some(user) = token_user(ctx).await? {
        return Ok(Some(user));
    }
    let Some(authorization) = ctx.header("authorization") else { return Ok(None) };
    let Some((user_id, scope)) = ctx.state::<Connections>().service.resolve(authorization).await? else {
        return Ok(None);
    };
    if !APP_PATHS.contains(&ctx.path()) {
        return Err(Error::forbidden("a connected app works through /mcp only"));
    }
    ctx.insert_extension(scope);
    ctx.state::<Auth>().accounts.by_id(&user_id).await
}

/// The user of an API token in the `Authorization` header, if it holds a live one.
async fn token_user(ctx: &Ctx) -> Result<Option<User>> {
    match ctx.header("authorization") {
        Some(authorization) => ctx.state::<Auth>().api_tokens.resolve(authorization).await,
        None => Ok(None),
    }
}

/// Runs after `signed_in`: only admins pass.
pub async fn admin(ctx: &Ctx) -> Result<()> {
    if current_user(ctx)?.role == Role::Admin { Ok(()) } else { Err(Error::forbidden("admins only")) }
}

/// Runs after `signed_in` on pages that show codes, such as invites: a connected app that may only view is
/// refused, since a code lets it change who plays or where messages go.
pub async fn full_access(ctx: &Ctx) -> Result<()> {
    match ctx.extension::<Scope>() {
        Some(Scope::View) => Err(Error::forbidden("this page shows invite or link codes, so it needs full control")),
        _ => Ok(()),
    }
}

/// The user of a request that passed `signed_in`.
pub fn current_user(ctx: &Ctx) -> Result<User> {
    ctx.require_extension()
}

/// The user of a request that passed `signed_in`, with their grants.
pub fn current_actor(ctx: &Ctx) -> Result<Actor> {
    ctx.require_extension()
}

/// The session of a request that passed `signed_in`.
pub fn current_session(ctx: &Ctx) -> Result<Session> {
    ctx.require_extension()
}

/// The session and user of a request, if its cookie names a live session; for routes open to everyone.
pub async fn resolve(ctx: &Ctx) -> Result<Option<(Session, User)>> {
    match SessionCookie::read(ctx) {
        Some(secret) => ctx.state::<Auth>().sessions.resolve(&secret).await,
        None => Ok(None),
    }
}
