//! Bridges: an always-on machine listens on a public port for a server that runs elsewhere, relays players
//! to it, and wakes it when they knock while it sleeps. See `docs/domains/bridges.md`.
//!
//! Control sends the whole set of bridges this machine serves; [`Bridges::apply`] opens, updates and closes
//! listeners to match it. Listeners and links outlive gateway sessions, so players keep playing while the
//! agent reconnects.

mod doorman;
pub mod link;
pub mod minecraft;
pub mod proxy;
mod raknet;
mod route;
mod steam;
mod tcp;
mod udp;
mod wake;
mod wake_list;

use std::collections::{HashMap, HashSet};
use std::io;
use std::net::IpAddr;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use demand_protocol::v1::{BridgeGame, BridgeSet, BridgeSpec, BridgeState, BridgeTraffic, BridgeTransport};
use futures_util::future::BoxFuture;
use tokio::sync::{mpsc, watch};
use tokio::task::JoinHandle;
use tokio_rustls::TlsAcceptor;

use crate::log;
use link::LinkHub;
use minecraft::LearnedStatuses;
use minecraft::limbo::Limbo;
use proxy::ProxiedPorts;
pub use route::{Route, Upstream};
pub use wake::Wake;

/// A running server is pinged this long after it comes online, to learn what its sleeping status shows.
const LEARN_AFTER: Duration = Duration::from_secs(5);
/// A large modpack can stay too busy to answer for a while after it says it is done.
const LEARN_TRIES: u32 = 12;
/// How often a taken port is tried again.
const BIND_AGAIN: Duration = Duration::from_secs(1);

/// Finds the address of a server's container, for games whose ports the bridge holds itself.
pub type Games = Arc<dyn Fn(String) -> BoxFuture<'static, io::Result<IpAddr>> + Send + Sync>;

/// What every connection handler shares.
#[derive(Clone)]
pub struct Context {
    pub hub: LinkHub,
    pub statuses: LearnedStatuses,
    pub wake: Wake,
    pub games: Games,
    pub limbo: Limbo,
}

impl Context {
    fn note_unreachable(&self, server_id: &str, error: &io::Error) {
        log(&format!("bridge: server {server_id} is not reachable: {error}"));
    }
}

/// One server's open ports on this machine.
struct Listener {
    port: u16,
    transport: BridgeTransport,
    routes: watch::Sender<Route>,
    tasks: Vec<JoinHandle<()>>,
}

/// The port game machines dial for links.
struct LinkPort {
    port: u16,
    acceptor: Arc<Mutex<TlsAcceptor>>,
    task: JoinHandle<()>,
}

/// Stops listener tasks and waits until they are gone, so their ports can be bound again at once.
async fn close(tasks: Vec<JoinHandle<()>>) {
    for task in tasks {
        task.abort();
        let _ = task.await;
    }
}

/// The bridges of this machine.
pub struct Bridges {
    context: Context,
    /// The gateway authority, PEM: game machines must present a certificate it signed.
    ca_pem: String,
    /// Loopback games that want a PROXY header, for the player counter.
    proxied: ProxiedPorts,
    /// Held for a whole `apply`, so sets are applied one at a time and in order.
    listeners: tokio::sync::Mutex<HashMap<String, Listener>>,
    link_port: tokio::sync::Mutex<Option<LinkPort>>,
    /// Whether the last set had any bridge, so the heartbeat reports traffic only then.
    serving: AtomicBool,
}

impl Bridges {
    /// Returns the bridges and the ids of servers players knocked on, for the gateway session to send. What
    /// they learn of servers is kept in the file `statuses`, if any.
    pub fn new(
        ca_pem: String,
        proxied: ProxiedPorts,
        statuses: Option<PathBuf>,
        games: Games,
    ) -> (Self, mpsc::UnboundedReceiver<String>) {
        let (wake, wakes) = Wake::new();
        let statuses = LearnedStatuses::open(statuses);
        let context = Context { hub: LinkHub::default(), statuses, wake, games, limbo: Limbo::default() };
        let bridges = Self {
            context,
            ca_pem,
            proxied,
            listeners: Default::default(),
            link_port: Default::default(),
            serving: AtomicBool::new(false),
        };
        (bridges, wakes)
    }

    /// Makes this machine serve exactly the bridges in `set`.
    pub async fn apply(&self, set: BridgeSet) {
        let routes: Vec<Route> = set.bridges.iter().map(Route::of).collect();
        self.context.hub.allow(allowed(&routes));
        let proxied = routes.iter().filter_map(|route| match route.upstream {
            Upstream::Loopback { port, proxy_protocol: true } | Upstream::Inside { port, proxy_protocol: true } => {
                Some(port)
            }
            _ => None,
        });
        self.proxied.set("bridges", proxied.collect());
        self.serving.store(!set.bridges.is_empty(), Ordering::Relaxed);
        let mut listeners = self.listeners.lock().await;
        if let Err(error) = self.open_link_port(&set).await {
            log(&format!("bridge: cannot open the link port {}: {error:#}", set.tunnel_port));
        }
        // Closed first, so a port that moves to another server or transport can be bound again.
        let mut closing = Vec::new();
        listeners.retain(|id, open| {
            let same = |spec: &&BridgeSpec| {
                &spec.server_id == id && spec.listen_port == u32::from(open.port) && spec.transport() == open.transport
            };
            let keep = set.bridges.iter().any(|spec| same(&spec));
            if !keep {
                closing.append(&mut open.tasks);
            }
            keep
        });
        close(closing).await;
        for spec in &set.bridges {
            let route = Route::of(spec);
            let Some(port) = u16::try_from(spec.listen_port).ok().filter(|port| *port > 0) else { continue };
            if route.keeps_players {
                self.context.limbo.keeps(port);
            }
            let was_running = match listeners.get(&spec.server_id) {
                Some(open) => open.routes.send_replace(route.clone()).state == BridgeState::Running,
                None => {
                    listeners.insert(spec.server_id.clone(), self.listen(spec, port, route.clone()));
                    false
                }
            };
            if !was_running && route.state == BridgeState::Running && route.game == BridgeGame::MinecraftJava {
                tokio::spawn(learn(route, self.context.clone()));
            }
        }
        self.context.statuses.retain(|id| set.bridges.iter().any(|spec| spec.server_id == id));
    }

    /// The link endpoint, for tests that connect a game machine to this bridge.
    pub fn hub(&self) -> &LinkHub {
        &self.context.hub
    }

    /// What the links carry, while this machine serves any bridge.
    pub fn traffic(&self) -> Option<BridgeTraffic> {
        self.serving.load(Ordering::Relaxed).then(|| self.context.hub.traffic())
    }

    fn listen(&self, spec: &BridgeSpec, port: u16, route: Route) -> Listener {
        let transport = spec.transport();
        let wants_tcp =
            matches!(transport, BridgeTransport::Tcp | BridgeTransport::TcpUdp | BridgeTransport::Unspecified);
        let wants_udp = matches!(transport, BridgeTransport::Udp | BridgeTransport::TcpUdp);
        let (routes, receiver) = watch::channel(route);
        let mut tasks = Vec::new();
        // Bound at once when the port is free, so it is open when this returns.
        if wants_tcp {
            let (bound, receiver, context) = (bind_tcp(port), receiver.clone(), self.context.clone());
            tasks.push(tokio::spawn(
                async move { tcp::serve(held(bound, port, bind_tcp).await, receiver, context).await },
            ));
        }
        if wants_udp {
            let (bound, context) = (bind_udp(port), self.context.clone());
            tasks.push(tokio::spawn(
                async move { udp::serve(held(bound, port, bind_udp).await, receiver, context).await },
            ));
        }
        log(&format!("bridge: server {} on port {port}", spec.server_id));
        Listener { port, transport, routes, tasks }
    }

    /// Opens, moves or closes the port game machines dial for links.
    async fn open_link_port(&self, set: &BridgeSet) -> anyhow::Result<()> {
        let mut current = self.link_port.lock().await;
        let port = u16::try_from(set.tunnel_port)?;
        let wanted = port > 0 && !set.tunnel_certificate_pem.is_empty();
        if wanted && let Some(open) = current.as_ref().filter(|open| open.port == port) {
            let acceptor = link::acceptor(&set.tunnel_certificate_pem, &set.tunnel_key_pem, &self.ca_pem)?;
            *lock(&open.acceptor) = acceptor;
            return Ok(());
        }
        if let Some(open) = current.take() {
            close(vec![open.task]).await;
        }
        if !wanted {
            return Ok(());
        }
        let acceptor = link::acceptor(&set.tunnel_certificate_pem, &set.tunnel_key_pem, &self.ca_pem)?;
        let listener = bind_tcp(port)?;
        let acceptor = Arc::new(Mutex::new(acceptor));
        let task = tokio::spawn(self.context.hub.clone().serve(listener, acceptor.clone()));
        log(&format!("bridge: links on port {port}"));
        *current = Some(LinkPort { port, acceptor, task });
        Ok(())
    }
}

/// Pings a Minecraft server that just came online and keeps its status for when it sleeps.
async fn learn(route: Route, context: Context) {
    for _ in 0..LEARN_TRIES {
        tokio::time::sleep(LEARN_AFTER).await;
        if let Ok(stream) = route.dial(&context, None).await
            && context.statuses.learn(&route.server_id, stream).await.is_ok()
        {
            return;
        }
    }
}

/// The servers each game machine may serve here, by its certificate's SHA-256.
fn allowed(routes: &[Route]) -> HashMap<String, HashSet<String>> {
    let mut allowed: HashMap<String, HashSet<String>> = HashMap::new();
    for route in routes {
        if let Upstream::Link { host_sha256 } = &route.upstream {
            allowed.entry(host_sha256.clone()).or_default().insert(route.server_id.clone());
        }
    }
    allowed
}

/// What `bind` gives once the port is free: a server that started before its bridge holds the port itself until
/// it stops, and players reach it there meanwhile.
async fn held<T>(mut bound: io::Result<T>, port: u16, bind: fn(u16) -> io::Result<T>) -> T {
    let mut told = false;
    loop {
        match bound {
            Ok(socket) => return socket,
            Err(error) if !told => log(&format!("bridge: cannot listen on port {port} yet: {error}")),
            Err(_) => {}
        }
        told = true;
        tokio::time::sleep(BIND_AGAIN).await;
        bound = bind(port);
    }
}

fn bind_tcp(port: u16) -> io::Result<tokio::net::TcpListener> {
    let listener = std::net::TcpListener::bind(("0.0.0.0", port))?;
    listener.set_nonblocking(true)?;
    tokio::net::TcpListener::from_std(listener)
}

fn bind_udp(port: u16) -> io::Result<tokio::net::UdpSocket> {
    let socket = std::net::UdpSocket::bind(("0.0.0.0", port))?;
    socket.set_nonblocking(true)?;
    tokio::net::UdpSocket::from_std(socket)
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}
