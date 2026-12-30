//! TCP on a bridge port: running servers get the player's bytes relayed both ways; sleeping ones are
//! woken, with the Minecraft status answered and players kept waiting by the bridge itself.

use std::time::Duration;

use demand_protocol::v1::{BridgeGame, BridgeState, BridgeWaiting};
use tokio::io::AsyncWriteExt;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;

use super::Context;
use super::minecraft::{self, Absent, Handshake, Intent};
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
        return forward(player, &route, routes, &context).await;
    }
    if route.game == BridgeGame::MinecraftJava {
        let Ok(handshake) = minecraft::handshake(&mut player).await else { return };
        // A status ping must not start the server: the multiplayer screen pings every saved server.
        let down = route.state != BridgeState::Starting && !route.keeps_players;
        let learned = context.statuses.get(&route.server_id);
        if down && route.wakes {
            let stranger = is_stranger(&player, &handshake, &route).await;
            if stranger && !route.start_queued {
                let absent = Absent { name: route.name.clone(), learned, notice: route.notice_to_strangers() };
                let _ = minecraft::answer(&mut player, &handshake, &absent).await;
                return;
            }
            if handshake.intent == Intent::Login && !stranger {
                context.wake.request(&route.server_id);
            }
        }
        if handshake.intent == Intent::Login
            && let Some(manner) = context.limbo.manner(&route, &handshake, learned.as_ref())
        {
            let returned = peers(&player).is_some_and(|peers| context.limbo.returns(&peers, &handshake));
            let _ = context.limbo.clone().wait(player, handshake, manner, returned, routes, &context).await;
            return;
        }
        let absent = Absent { name: route.name.clone(), learned, notice: route.notice() };
        let _ = minecraft::answer(&mut player, &handshake, &absent).await;
        return;
    }
    if route.state != BridgeState::Starting {
        // Nothing in a protocol the bridge does not know says who this is.
        if !route.wakes || route.wake_list.is_some() {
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
    forward(player, &route, routes, &context).await;
}

/// Whether the server starts only for some players, and nothing says that this is one of them. The multiplayer
/// screen's ping never does.
async fn is_stranger(player: &TcpStream, handshake: &Handshake, route: &Route) -> bool {
    let Some(list) = &route.wake_list else { return false };
    if handshake.intent == Intent::Status {
        return !route.saving;
    }
    !minecraft::peek_name(player).await.is_ok_and(|name| list.has_name(&name))
}

/// Relays the player to the game until either side closes.
async fn forward(mut player: TcpStream, route: &Route, routes: watch::Receiver<Route>, context: &Context) {
    let Some(peers) = peers(&player) else { return };
    // Read when the player may have to be kept later, or while one the limbo sent on is still to come.
    let looks = route.waiting != BridgeWaiting::Unspecified || context.limbo.expects(&peers);
    let mut handshake = None;
    if route.game == BridgeGame::MinecraftJava && looks && !minecraft::is_ancient(&player).await {
        let Ok(read) = minecraft::handshake(&mut player).await else { return };
        handshake = Some(read);
    }
    let mut game = match route.dial(context, Some(peers)).await {
        Ok(game) => game,
        Err(error) => return context.note_unreachable(&route.server_id, &error),
    };
    let Some(handshake) = handshake else {
        let _ = tokio::io::copy_bidirectional(&mut player, &mut game).await;
        return;
    };
    if game.write_all(&handshake.framed(context.limbo.returns(&peers, &handshake))).await.is_err() {
        return;
    }
    if route.waiting == BridgeWaiting::Unspecified || handshake.intent != Intent::Login {
        let _ = tokio::io::copy_bidirectional(&mut player, &mut game).await;
        return;
    }
    let _ = minecraft::limbo::relay(player, game, &handshake, routes, &context.limbo).await;
}

fn peers(player: &TcpStream) -> Option<Peers> {
    Some(Peers { player: player.peer_addr().ok()?, bridge: player.local_addr().ok()? })
}
