//! Bridges: an always-on machine listens on a public port for a server that runs elsewhere, relays players
//! to it, and wakes it when they knock while it sleeps. See `docs/domains/bridges.md`.
//!
//! Control sends the whole set of bridges this machine serves; [`Bridges::apply`] opens, updates and closes
//! listeners to match it. Listeners outlive gateway sessions, so players keep playing while the agent
//! reconnects.

pub mod minecraft;
mod route;
mod tcp;
pub mod tunnel;
mod udp;
mod wake;

use std::collections::HashMap;
use std::io;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use demand_protocol::v1::{BridgeGame, BridgeSet, BridgeSpec, BridgeState, BridgeTransport, bridge_spec};
use tokio::sync::{mpsc, watch};
use tokio::task::JoinHandle;
use tokio_rustls::TlsAcceptor;

use crate::log;
use minecraft::Versions;
pub use route::{Route, Upstream};
use tunnel::TunnelHub;
pub use wake::Wake;

/// A running server is pinged this long after it comes online, to learn its version for the sleeping status.
const LEARN_AFTER: Duration = Duration::from_secs(5);
const LEARN_TRIES: u32 = 3;

/// What every connection handler shares.
#[derive(Clone)]
pub struct Context {
    pub hub: TunnelHub,
    pub versions: Versions,
    pub wake: Wake,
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

struct TunnelPort {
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
    /// The gateway authority, PEM: tunnel hosts must present a certificate it signed.
    ca_pem: String,
    /// Held for a whole `apply`, so sets are applied one at a time and in order.
    listeners: tokio::sync::Mutex<HashMap<String, Listener>>,
    tunnel: tokio::sync::Mutex<Option<TunnelPort>>,
}

impl Bridges {
    /// Returns the bridges and the ids of servers players knocked on, for the gateway session to send.
    pub fn new(ca_pem: String) -> (Self, mpsc::UnboundedReceiver<String>) {
        let (wake, wakes) = Wake::new();
        let context = Context { hub: TunnelHub::default(), versions: Versions::default(), wake };
        let bridges = Self { context, ca_pem, listeners: Default::default(), tunnel: Default::default() };
        (bridges, wakes)
    }

    /// Makes this machine serve exactly the bridges in `set`.
    pub async fn apply(&self, set: BridgeSet) {
        let tunnels = set.bridges.iter().filter_map(|spec| match &spec.upstream {
            Some(bridge_spec::Upstream::Tunnel(tunnel)) => {
                Some((spec.server_id.clone(), tunnel.host_certificate_sha256.clone()))
            }
            _ => None,
        });
        self.context.hub.allow(tunnels.collect());
        let mut listeners = self.listeners.lock().await;
        if let Err(error) = self.open_tunnel_port(&set).await {
            log(&format!("bridge: cannot open the tunnel port {}: {error:#}", set.tunnel_port));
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
            let was_running = match listeners.get(&spec.server_id) {
                Some(open) => open.routes.send_replace(route.clone()).state == BridgeState::Running,
                None => {
                    match self.listen(spec, port, route.clone()) {
                        Ok(listener) => {
                            listeners.insert(spec.server_id.clone(), listener);
                        }
                        Err(error) => log(&format!("bridge: cannot listen on port {port}: {error}")),
                    }
                    false
                }
            };
            if !was_running && route.state == BridgeState::Running && route.game == BridgeGame::MinecraftJava {
                tokio::spawn(learn(route, self.context.clone()));
            }
        }
        self.context.versions.retain(|id| listeners.contains_key(id));
    }

    /// The tunnel endpoint, for tests that connect a host to this bridge.
    pub fn hub(&self) -> &TunnelHub {
        &self.context.hub
    }

    fn listen(&self, spec: &BridgeSpec, port: u16, route: Route) -> io::Result<Listener> {
        let (routes, receiver) = watch::channel(route);
        let mut tasks = Vec::new();
        let transport = spec.transport();
        if matches!(transport, BridgeTransport::Tcp | BridgeTransport::TcpUdp | BridgeTransport::Unspecified) {
            let listener = std::net::TcpListener::bind(("0.0.0.0", port))?;
            listener.set_nonblocking(true)?;
            let listener = tokio::net::TcpListener::from_std(listener)?;
            tasks.push(tokio::spawn(tcp::serve(listener, receiver.clone(), self.context.clone())));
        }
        if matches!(transport, BridgeTransport::Udp | BridgeTransport::TcpUdp) {
            let socket = std::net::UdpSocket::bind(("0.0.0.0", port))?;
            socket.set_nonblocking(true)?;
            let socket = tokio::net::UdpSocket::from_std(socket)?;
            tasks.push(tokio::spawn(udp::serve(socket, receiver, self.context.clone())));
        }
        log(&format!("bridge: server {} on port {port}", spec.server_id));
        Ok(Listener { port, transport, routes, tasks })
    }

    /// Opens, moves or closes the port game hosts dial for reverse tunnels.
    async fn open_tunnel_port(&self, set: &BridgeSet) -> anyhow::Result<()> {
        let mut current = self.tunnel.lock().await;
        let port = u16::try_from(set.tunnel_port)?;
        let wanted = port > 0 && !set.tunnel_certificate_pem.is_empty();
        if wanted && let Some(open) = current.as_ref().filter(|open| open.port == port) {
            let acceptor = tunnel::acceptor(&set.tunnel_certificate_pem, &set.tunnel_key_pem, &self.ca_pem)?;
            *lock(&open.acceptor) = acceptor;
            return Ok(());
        }
        if let Some(open) = current.take() {
            close(vec![open.task]).await;
        }
        if !wanted {
            return Ok(());
        }
        let acceptor = tunnel::acceptor(&set.tunnel_certificate_pem, &set.tunnel_key_pem, &self.ca_pem)?;
        let listener = std::net::TcpListener::bind(("0.0.0.0", port))?;
        listener.set_nonblocking(true)?;
        let listener = tokio::net::TcpListener::from_std(listener)?;
        let acceptor = Arc::new(Mutex::new(acceptor));
        let task = tokio::spawn(self.context.hub.clone().serve(listener, acceptor.clone()));
        log(&format!("bridge: tunnels on port {port}"));
        *current = Some(TunnelPort { port, acceptor, task });
        Ok(())
    }
}

/// Pings a Minecraft server that just came online and keeps its version for the sleeping status.
async fn learn(route: Route, context: Context) {
    for _ in 0..LEARN_TRIES {
        tokio::time::sleep(LEARN_AFTER).await;
        if let Ok(mut stream) = route.dial(&context.hub).await
            && context.versions.learn(&route.server_id, &mut stream).await.is_ok()
        {
            return;
        }
    }
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}
