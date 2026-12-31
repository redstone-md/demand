//! Servers as the lists of several modules show them: with state, players, owner and artwork.

use voltrs::prelude::*;

use super::view::{PlayersView, ServerView};
use crate::access::domain::Actor;
use crate::access::presentation::owners::OwnerNames;
use crate::art::Art;
use crate::art::domain::ArtView;
use crate::lifecycle::Lifecycle;
use crate::machines::Machines;
use crate::servers::Servers;
use crate::servers::domain::Server;

/// A page of `actor`'s own servers and those shared with them, newest first, with their state and players, and how many there are.
pub(crate) async fn server_views(ctx: &Ctx, actor: &Actor, offset: u64, limit: u64) -> Result<(Vec<ServerView>, u64)> {
    let result = ctx.state::<Servers>().service.list(actor, offset, limit).await?;
    Ok((views_of(ctx, actor, result.servers).await?, result.total))
}

/// `servers` as `actor` sees them, in their order.
pub(super) async fn views_of(ctx: &Ctx, actor: &Actor, servers: Vec<Server>) -> Result<Vec<ServerView>> {
    let mut names = OwnerNames::default();
    let mut views = Vec::with_capacity(servers.len());
    let subjects: Vec<_> = servers.iter().map(ServerView::art_subject).collect();
    let art = ctx.state::<Art>().service.views(&subjects).await?;
    for (server, art) in servers.into_iter().zip(art) {
        views.push(server_view(ctx, actor, &mut names, server, art).await?);
    }
    Ok(views)
}

/// One server as `actor` sees it, with its state and players.
pub(crate) async fn server_view(
    ctx: &Ctx,
    actor: &Actor,
    names: &mut OwnerNames,
    server: Server,
    art: ArtView,
) -> Result<ServerView> {
    let machines = &ctx.state::<Machines>().service;
    let run = ctx.state::<Servers>().service.run(&server, machines).await?;
    let players = PlayersView::of(&server, machines, &ctx.state::<Lifecycle>().idle);
    let owner = names.of(ctx, actor, &server.owner_id).await?;
    let capabilities = actor.capabilities(&server.owner_id, Some(&server.id));
    Ok(ServerView::new(server, run, players, art).for_viewer(owner, capabilities))
}
