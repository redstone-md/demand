//! TCP on a bridge port: running servers get the player's bytes relayed both ways; sleeping ones are
//! woken, with the Minecraft status answered and players kept waiting by the bridge itself.

use std::time::Duration;

use demand_protocol::v1::{BridgeGame, BridgeState};
use tokio::io::AsyncWriteExt;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;

use super::Context;
use super::minecraft::{self, Absent, Intent};
use super::route::{Peers, Route, START_WAIT};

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
        // A status ping must not start the server: the multiplayer screen pings every saved server.
        if handshake.intent == Intent::Login && route.state != BridgeState::Starting && route.wakes {
            context.wake.request(&route.server_id);
        }
        let learned = context.statuses.get(&route.server_id);
        if handshake.intent == Intent::Login
            && let Some(manner) = context.limbo.manner(&route, &handshake, learned.as_ref())
        {
            let _ = context.limbo.clone().wait(player, handshake, manner, routes, &context).await;
            return;
        }
        let absent = Absent { name: route.name.clone(), learned, notice: route.notice() };
        let _ = minecraft::answer(&mut player, &handshake, &absent).await;
        return;
    }
    if route.state != BridgeState::Starting {
        if !route.wakes {
            return;
        }
        context.wake.request(&route.server_id);
    }
    // A start of several minutes, such as a machine being created, outlasts any client's patience.
    if route.starts_slowly() {
        return;
    }
    let running = routes.wait_for(|route| route.state == BridgeState::Running || route.starts_slowly());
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
    // Only a player the limbo just sent back is read; everybody else is passed on untouched.
    let returned = route.game == BridgeGame::MinecraftJava && peers.is_some_and(|peers| context.limbo.sent(&peers));
    let mut hello = Vec::new();
    if returned {
        let Ok(handshake) = minecraft::handshake(&mut player).await else { return };
        hello = handshake.framed(true);
    }
    match route.dial(context, peers).await {
        Ok(mut game) => {
            if game.write_all(&hello).await.is_err() {
                return;
            }
            let _ = tokio::io::copy_bidirectional(&mut player, &mut game).await;
        }
        Err(error) => context.note_unreachable(&route.server_id, &error),
    }
}
