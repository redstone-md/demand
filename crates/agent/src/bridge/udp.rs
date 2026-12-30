//! UDP on a bridge port. Each player address is a flow with its own upstream: a stream on a link, or a
//! loopback socket when the game runs here. Replies go back to the player the flow belongs to, and a flow
//! silent both ways for a minute ends.

use std::collections::HashMap;
use std::io;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};

use demand_protocol::v1::BridgeState;
use futures_util::{SinkExt, StreamExt};
use tokio::net::UdpSocket;
use tokio::sync::{mpsc, watch};
use tokio::time::Instant;
use tokio_util::bytes::Bytes;
use tokio_util::codec::{Framed, LengthDelimitedCodec};

use super::Context;
use super::doorman::{Doorman, Verdict};
use super::link::wire::{self, Opening};
use super::link::{FLOW_IDLE, LinkStream};
use super::proxy::Transport;
use super::route::{Peers, Route, Upstream};

/// More player addresses than this at once is a flood, not players; new ones are dropped.
const MAX_FLOWS: usize = 512;
/// Larger than any game datagram and the usual path MTU.
const BUFFER: usize = 65_536;
/// Datagrams that wait for a flow's upstream; past this they are dropped, as a network would.
const QUEUE: usize = 64;

type Flows = Arc<Mutex<HashMap<SocketAddr, mpsc::Sender<Bytes>>>>;

/// Relays datagrams until the task is aborted.
pub async fn serve(socket: UdpSocket, routes: watch::Receiver<Route>, context: Context) {
    let socket = Arc::new(socket);
    let Ok(bridge) = socket.local_addr() else { return };
    let flows: Flows = Arc::default();
    let mut doorman = Doorman::default();
    let mut buffer = vec![0; BUFFER];
    loop {
        let Ok((length, player)) = socket.recv_from(&mut buffer).await else { continue };
        let route = routes.borrow().clone();
        if route.state != BridgeState::Running {
            let sleeps = route.state == BridgeState::Sleeping && route.wakes;
            match &route.wake_list {
                // The first packet starts the server; the game's own retries get through once it runs.
                None if sleeps => context.wake.request(&route.server_id),
                Some(list) if sleeps || route.state == BridgeState::Starting => {
                    let answers = match doorman.meet(player, &buffer[..length]) {
                        None => continue,
                        Some(Verdict::Answer(answers)) => answers,
                        Some(Verdict::Caller(caller)) => {
                            let listed = list.has_steam_id(caller.steam_id);
                            if listed && sleeps {
                                context.wake.request(&route.server_id);
                            }
                            let stranger = sleeps && !listed && !route.start_queued;
                            let notice = if stranger { route.notice_to_strangers() } else { route.notice() };
                            caller.farewell(&notice.plain()).into_iter().collect()
                        }
                    };
                    for answer in answers {
                        let _ = socket.send_to(&answer, player).await;
                    }
                }
                _ => {}
            }
            continue;
        }
        let datagram = Bytes::copy_from_slice(&buffer[..length]);
        let peers = Peers { player, bridge };
        if let Some(flow) = flow_of(&flows, peers, &socket, route, &context) {
            let _ = flow.try_send(datagram);
        }
    }
}

/// The player's flow, started if it has none and there is room.
fn flow_of(
    flows: &Flows,
    peers: Peers,
    socket: &Arc<UdpSocket>,
    route: Route,
    context: &Context,
) -> Option<mpsc::Sender<Bytes>> {
    let mut open = lock(flows);
    if let Some(flow) = open.get(&peers.player).filter(|flow| !flow.is_closed()) {
        return Some(flow.clone());
    }
    open.retain(|_, flow| !flow.is_closed());
    if open.len() >= MAX_FLOWS {
        return None;
    }
    let (sender, queue) = mpsc::channel(QUEUE);
    open.insert(peers.player, sender.clone());
    tokio::spawn(relay(socket.clone(), peers, route, context.clone(), queue));
    Some(sender)
}

/// One flow, until it is idle both ways or its upstream fails.
async fn relay(socket: Arc<UdpSocket>, peers: Peers, route: Route, context: Context, mut queue: mpsc::Receiver<Bytes>) {
    let mut upstream = match FlowUpstream::open(&route, &context, peers).await {
        Ok(upstream) => upstream,
        Err(error) => return context.note_unreachable(&route.server_id, &error),
    };
    let mut buffer = vec![0; BUFFER];
    let mut last = Instant::now();
    loop {
        tokio::select! {
            datagram = queue.recv() => {
                let Some(datagram) = datagram else { return };
                last = Instant::now();
                if upstream.send(datagram).await.is_err() {
                    return;
                }
            }
            reply = upstream.recv(&mut buffer) => match reply {
                Ok(Some(reply)) => {
                    last = Instant::now();
                    let _ = socket.send_to(&reply, peers.player).await;
                }
                Ok(None) => {}
                Err(_) => return,
            },
            () = tokio::time::sleep_until(last + FLOW_IDLE) => return,
        }
    }
}

/// Where a flow's datagrams go.
enum FlowUpstream {
    /// Length-prefixed frames on a stream of a link.
    Link(Framed<LinkStream, LengthDelimitedCodec>),
    /// A socket to the game on this machine; `header` goes in front of each datagram.
    Loopback { socket: UdpSocket, header: Vec<u8> },
}

impl FlowUpstream {
    async fn open(route: &Route, context: &Context, peers: Peers) -> io::Result<Self> {
        let header = Peers::header(Some(peers), Transport::Datagram);
        if let Some((game, proxy_protocol)) = route.local(&context.games).await? {
            let here = if game.ip().is_loopback() { game.ip() } else { std::net::Ipv4Addr::UNSPECIFIED.into() };
            let socket = UdpSocket::bind((here, 0)).await?;
            socket.connect(game).await?;
            return Ok(Self::Loopback { socket, header: if proxy_protocol { header } else { Vec::new() } });
        }
        match &route.upstream {
            Upstream::Link { host_sha256 } => {
                let opening = Opening {
                    transport: Transport::Datagram,
                    server_id: route.server_id.clone(),
                    proxy_header: header,
                };
                Ok(Self::Link(wire::datagrams(context.hub.open(host_sha256, &opening).await?)))
            }
            _ => Err(io::Error::new(io::ErrorKind::NotConnected, "no upstream for this server")),
        }
    }

    async fn send(&mut self, datagram: Bytes) -> io::Result<()> {
        match self {
            Self::Link(frames) => frames.send(datagram).await,
            Self::Loopback { socket, header } if header.is_empty() => socket.send(&datagram).await.map(drop),
            Self::Loopback { socket, header } => socket.send(&[header.as_slice(), &datagram].concat()).await.map(drop),
        }
    }

    /// The next reply; `None` for a passing error, such as the game's port refusing before it is up.
    async fn recv(&mut self, buffer: &mut [u8]) -> io::Result<Option<Bytes>> {
        match self {
            Self::Link(frames) => match frames.next().await {
                Some(frame) => Ok(Some(frame?.freeze())),
                None => Err(io::ErrorKind::UnexpectedEof.into()),
            },
            Self::Loopback { socket, .. } => match socket.recv(buffer).await {
                Ok(length) => Ok(Some(Bytes::copy_from_slice(&buffer[..length]))),
                Err(_) => Ok(None),
            },
        }
    }
}

fn lock(flows: &Flows) -> std::sync::MutexGuard<'_, HashMap<SocketAddr, mpsc::Sender<Bytes>>> {
    flows.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}
