//! UDP on a bridge port, direct upstreams only: each player address gets its own socket to the game, so
//! replies find their way back, and it is dropped after a while without traffic.

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use demand_protocol::v1::BridgeState;
use tokio::net::UdpSocket;
use tokio::sync::watch;

use super::Context;
use super::route::{Route, Upstream};

/// A player silent for this long has left; its upstream socket is closed.
const IDLE: Duration = Duration::from_secs(120);
/// More player addresses than this at once is a flood, not players; new ones are dropped.
const MAX_PEERS: usize = 512;
/// Larger than any game datagram and the usual path MTU.
const BUFFER: usize = 65_536;

type Peers = Arc<Mutex<HashMap<SocketAddr, Arc<UdpSocket>>>>;

/// Relays datagrams until the task is aborted.
pub async fn serve(socket: UdpSocket, routes: watch::Receiver<Route>, context: Context) {
    let socket = Arc::new(socket);
    let peers: Peers = Arc::default();
    let mut buffer = vec![0; BUFFER];
    loop {
        let Ok((length, player)) = socket.recv_from(&mut buffer).await else { continue };
        let route = routes.borrow().clone();
        if route.state != BridgeState::Running {
            // The first packet starts the server; the game's own retries get through once it runs.
            if route.state == BridgeState::Sleeping {
                context.wake.request(&route.server_id);
            }
            continue;
        }
        let Upstream::Direct(address) = &route.upstream else { continue };
        let known = lock(&peers).get(&player).cloned();
        let upstream = match known {
            Some(upstream) => upstream,
            None => match open(&socket, &peers, player, address).await {
                Some(upstream) => upstream,
                None => continue,
            },
        };
        let _ = upstream.send(&buffer[..length]).await;
    }
}

/// A socket to the game for `player`, with a task that sends the game's replies back to it.
async fn open(socket: &Arc<UdpSocket>, peers: &Peers, player: SocketAddr, address: &str) -> Option<Arc<UdpSocket>> {
    if lock(peers).len() >= MAX_PEERS {
        return None;
    }
    let target = tokio::net::lookup_host(address).await.ok()?.next()?;
    let local: SocketAddr = if target.is_ipv4() { ([0, 0, 0, 0], 0).into() } else { ([0u16; 8], 0).into() };
    let upstream = Arc::new(UdpSocket::bind(local).await.ok()?);
    upstream.connect(target).await.ok()?;
    lock(peers).insert(player, upstream.clone());
    let (socket, peers, replies) = (socket.clone(), peers.clone(), upstream.clone());
    tokio::spawn(async move {
        let mut buffer = vec![0; BUFFER];
        while let Ok(Ok(length)) = tokio::time::timeout(IDLE, replies.recv(&mut buffer)).await {
            let _ = socket.send_to(&buffer[..length], player).await;
        }
        lock(&peers).remove(&player);
    });
    Some(upstream)
}

fn lock(peers: &Peers) -> std::sync::MutexGuard<'_, HashMap<SocketAddr, Arc<UdpSocket>>> {
    peers.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}
