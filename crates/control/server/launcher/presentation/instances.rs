//! The servers as the launcher lists them.

use voltrs::prelude::*;

use super::answer::service;
use crate::art::Art;
use crate::bridges::Bridges;
use crate::launcher::domain::{Content, InstanceInfo, InstanceStatus, LauncherServer, Player, WireLoader};
use crate::lifecycle::Lifecycle;
use crate::machines::Machines;
use crate::machines::domain::RunPhase;
use crate::servers::Servers;
use crate::servers::domain::Server;
use crate::servers::presentation::view::{PlayersView, ServerView};

/// The listed servers whose files are ready; one that cannot be described is left out. The launcher asks before the
/// player signs in too: `viewer` is `None` then, and the servers' addresses stay unsaid.
pub async fn instances(ctx: &Ctx, viewer: Option<&Player>) -> Result<Vec<InstanceInfo>> {
    let mut instances = Vec::new();
    for listed in service(ctx).listed().await? {
        let Some(content) = service(ctx).content(&listed.server_id).await else { continue };
        let Some(server) = ctx.state::<Servers>().service.find(&listed.server_id).await? else { continue };
        instances.push(instance(ctx, viewer, listed, &server, &content).await?);
    }
    instances.sort_by_key(|instance| instance.name.to_lowercase());
    Ok(instances)
}

async fn instance(
    ctx: &Ctx,
    viewer: Option<&Player>,
    listed: LauncherServer,
    server: &Server,
    content: &Content,
) -> Result<InstanceInfo> {
    let machines = &ctx.state::<Machines>().service;
    let players = PlayersView::of(server, machines, &ctx.state::<Lifecycle>().idle);
    let art = ctx.state::<Art>().service.view(ServerView::art_subject(server)).await?;
    let banner =
        art.banner_url.map(|url| if url.starts_with('/') { format!("{}{url}", service(ctx).address()) } else { url });
    let status = status(ctx, viewer, server).await?;
    let address = if viewer.is_some() { address(ctx, &listed, server).await? } else { String::new() };
    let build_id = listed.build(content);
    Ok(InstanceInfo {
        banner_url: banner,
        id: server.id.clone(),
        name: server.name.clone(),
        description: listed.description,
        minecraft_version: content.engine.game_version.clone(),
        loader: WireLoader::from(&content.engine),
        address,
        status,
        players_online: players.as_ref().map_or(0, |players| players.online),
        players_max: players.and_then(|players| players.max).unwrap_or(0),
        build_id,
    })
}

/// The launcher joins by itself only what is `Running`: so is a sleeping server whose bridge starts it and keeps
/// the player waiting meanwhile, and one that starts for a player whose game still loads.
async fn status(ctx: &Ctx, viewer: Option<&Player>, server: &Server) -> Result<InstanceStatus> {
    let run = ctx.state::<Servers>().service.run(server, &ctx.state::<Machines>().service).await?;
    let phase = run.map_or(RunPhase::Offline, |run| run.phase);
    if phase == RunPhase::Online {
        return Ok(InstanceStatus::Running);
    }
    let bridge = ctx.state::<Bridges>().service.get(&server.id).await?;
    if phase != RunPhase::Failed && bridge.is_some_and(|bridge| bridge.wakes) {
        return Ok(InstanceStatus::Running);
    }
    if phase == RunPhase::Starting && viewer.is_some_and(|player| service(ctx).expects(&player.id, &server.id)) {
        return Ok(InstanceStatus::Running);
    }
    Ok(match phase {
        RunPhase::Offline => InstanceStatus::Stopped,
        RunPhase::Waking | RunPhase::Starting | RunPhase::Online => InstanceStatus::Starting,
        RunPhase::Installing => InstanceStatus::Installing,
        RunPhase::Stopping => InstanceStatus::Stopping,
        RunPhase::Failed => InstanceStatus::Crashed,
    })
}

/// `host:port` for players: the server's own name when it has one. While its machine is off, the last one known.
async fn address(ctx: &Ctx, listed: &LauncherServer, server: &Server) -> Result<String> {
    let servers = &ctx.state::<Servers>().service;
    let public = servers.public_address(server, &ctx.state::<Machines>().service).await?;
    let port = public.as_ref().map_or(server.port, |address| address.port);
    let domain = crate::domains::presentation::panel(ctx, server).await.and_then(|panel| panel.connect);
    let known = match domain {
        Some(domain) if domain.contains(':') => Some(domain),
        Some(domain) => Some(format!("{domain}:{port}")),
        None => public.and_then(|address| address.joined()),
    };
    if let Some(address) = known.as_ref().filter(|_| known != listed.address) {
        service(ctx).note_address(&listed.server_id, address).await?;
    }
    Ok(known.or_else(|| listed.address.clone()).unwrap_or_default())
}
