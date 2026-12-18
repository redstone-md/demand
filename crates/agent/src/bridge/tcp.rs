//! TCP on a bridge port: running servers get the player's bytes relayed both ways; sleeping ones are
//! woken, with the Minecraft status and disconnect answered by the bridge itself.

use std::time::Duration;

use demand_protocol::v1::{BridgeGame, BridgeState};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;

use super::Context;
use super::minecraft::{self, Intent, Notice};
use super::route::{Peers, Route};

/// How long a generic client is held open while its server starts; most clients give up sooner.
const START_WAIT: Duration = Duration::from_secs(120);

/// Accepts players until the task is aborted.
pub async fn serve(listener: TcpListener, routes: watch::Receiver<Route>, context: Context) {
    loop {
        let player = match listener.accept().await {
            Ok((player, _)) => player,
            Err(_) => {
                tokio::time::sleep(Duration::from_millis(200)).await;
                continue;
            }
        };
        tokio::spawn(handle(player, routes.clone(), context.clone()));
    }
}

async fn handle(mut player: TcpStream, mut routes: watch::Receiver<Route>, context: Context) {
    let _ = player.set_nodelay(true);
    let route = routes.borrow_and_update().clone();
    if route.state == BridgeState::Running {
        return forward(player, &route, &context).await;
    }
    if route.game == BridgeGame::MinecraftJava {
        let Ok(handshake) = minecraft::handshake(&mut player).await else { return };
        let sleeping = route.state != BridgeState::Starting;
        // A status ping must not start the server: the multiplayer screen pings every saved server.
        if handshake.intent == Intent::Login && sleeping {
            context.wake.request(&route.server_id);
        }
        let minutes = route.starting_minutes;
        let notice = if sleeping { Notice::Sleeping(minutes) } else { Notice::Starting(minutes) };
        let version = context.versions.get(&route.server_id);
        let _ = minecraft::answer(&mut player, handshake, notice, version.as_ref()).await;
        return;
    }
    if route.state != BridgeState::Starting {
        context.wake.request(&route.server_id);
    }
    // A start of several minutes, such as a machine being created, outlasts any client's patience.
    if route.starting_minutes > 1 {
        return;
    }
    let running = routes.wait_for(|route| route.state == BridgeState::Running || route.starting_minutes > 1);
    // Cloned in the match so the watch is not borrowed while relaying, which would block route updates.
    let route = match tokio::time::timeout(START_WAIT, running).await {
        Ok(Ok(route)) if route.state == BridgeState::Running => route.clone(),
        _ => return,
    };
    forward(player, &route, &context).await;
}

/// Relays the player to the game until either side closes.
async fn forward(mut player: TcpStream, route: &Route, context: &Context) {
    let peers = match (player.peer_addr(), player.local_addr()) {
        (Ok(player), Ok(bridge)) => Some(Peers { player, bridge }),
        _ => return,
    };
    match route.dial(&context.hub, peers).await {
        Ok(mut game) => {
            let _ = tokio::io::copy_bidirectional(&mut player, &mut game).await;
        }
        Err(error) => context.note_unreachable(&route.server_id, &error),
    }
}
