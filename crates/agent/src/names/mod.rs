//! Answers DNS for names whose address depends on the player's country. Control delegates such a name to the machines
//! that are the server's bridges, so whoever cannot reach one of them asks another.

mod places;
mod zone;

use std::collections::HashMap;
use std::io;
use std::net::{IpAddr, SocketAddr, UdpSocket as StdUdpSocket};
use std::sync::Arc;
use std::time::Duration;

use demand_protocol::v1::NameSet;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream, UdpSocket};
use tokio::sync::{Mutex, Semaphore, watch};
use tokio::task::JoinHandle;

use crate::log;
use zone::Zones;

const PORT: u16 = 53;
/// The most questions over TCP answered at once; the rest wait.
const CONNECTIONS: usize = 64;
/// How long a TCP connection may stay silent.
const SILENT: Duration = Duration::from_secs(5);
/// Between two tries at a port something else holds.
const AGAIN: Duration = Duration::from_secs(10);
/// A public resolver; nothing is sent to it, only the way there is looked up.
const OUTSIDE: [&str; 2] = ["1.1.1.1:53", "[2606:4700:4700::1111]:53"];

type Current = watch::Receiver<Arc<Zones>>;

/// The names this machine serves; it goes on answering while control is away.
pub struct Names {
    port: u16,
    zones: watch::Sender<Arc<Zones>>,
    listening: Mutex<HashMap<IpAddr, [JoinHandle<()>; 2]>>,
}

impl Default for Names {
    fn default() -> Self {
        Self::new()
    }
}

impl Names {
    pub fn new() -> Self {
        Self::on_port(PORT)
    }

    /// On another port than resolvers ask at, for tests.
    pub fn on_port(port: u16) -> Self {
        Self { port, zones: watch::Sender::default(), listening: Mutex::default() }
    }

    /// Makes this machine answer for exactly the names in `set`.
    pub async fn apply(&self, set: NameSet) {
        let mut wanted: Vec<IpAddr> = match set.names.is_empty() {
            true => Vec::new(),
            false => set.addresses.iter().filter_map(|address| here(address.parse().ok()?)).collect(),
        };
        wanted.sort_unstable();
        wanted.dedup();
        self.zones.send_replace(Arc::new(Zones::new(set)));
        let mut listening = self.listening.lock().await;
        let gone: Vec<IpAddr> = listening.keys().filter(|ip| !wanted.contains(ip)).copied().collect();
        for task in gone.iter().filter_map(|ip| listening.remove(ip)).flatten() {
            task.abort();
            let _ = task.await;
        }
        for ip in wanted {
            listening.entry(ip).or_insert_with(|| {
                let at = SocketAddr::new(ip, self.port);
                log(&format!("names: answering DNS on {at}"));
                [tokio::spawn(udp(at, self.zones.subscribe())), tokio::spawn(tcp(at, self.zones.subscribe()))]
            });
        }
    }
}

/// The address of this machine that `public` arrives at: itself, or behind NAT the one connections leave from.
fn here(public: IpAddr) -> Option<IpAddr> {
    if StdUdpSocket::bind((public, 0)).is_ok() {
        return Some(public);
    }
    let (any, outside) = match public {
        IpAddr::V4(_) => ("0.0.0.0:0", OUTSIDE[0]),
        IpAddr::V6(_) => ("[::]:0", OUTSIDE[1]),
    };
    let socket = StdUdpSocket::bind(any).ok()?;
    socket.connect(outside).ok()?;
    Some(socket.local_addr().ok()?.ip())
}

/// What `bind` gives once nothing else holds the port.
async fn held<T>(at: SocketAddr, protocol: &str, bind: fn(SocketAddr) -> io::Result<T>) -> T {
    let mut told = false;
    loop {
        match bind(at) {
            Ok(socket) => return socket,
            Err(error) if !told => log(&format!("names: cannot listen on {at} over {protocol} yet: {error}")),
            Err(_) => {}
        }
        told = true;
        tokio::time::sleep(AGAIN).await;
    }
}

fn bind_udp(at: SocketAddr) -> io::Result<UdpSocket> {
    let socket = StdUdpSocket::bind(at)?;
    socket.set_nonblocking(true)?;
    UdpSocket::from_std(socket)
}

fn bind_tcp(at: SocketAddr) -> io::Result<TcpListener> {
    let listener = std::net::TcpListener::bind(at)?;
    listener.set_nonblocking(true)?;
    TcpListener::from_std(listener)
}

async fn udp(at: SocketAddr, zones: Current) {
    let socket = held(at, "UDP", bind_udp).await;
    let mut query = [0; 4096];
    loop {
        // Errors here are about an earlier answer that did not arrive.
        let Ok((length, from)) = socket.recv_from(&mut query).await else { continue };
        let answer = zones.borrow().answer(&query[..length], from.ip());
        if let Some(answer) = answer {
            let _ = socket.send_to(&answer, from).await;
        }
    }
}

async fn tcp(at: SocketAddr, zones: Current) {
    let listener = held(at, "TCP", bind_tcp).await;
    let room = Arc::new(Semaphore::new(CONNECTIONS));
    loop {
        let Ok(place) = room.clone().acquire_owned().await else { return };
        let Ok((stream, from)) = listener.accept().await else {
            // Out of file descriptors, most likely: trying at once would only spin.
            tokio::time::sleep(Duration::from_millis(100)).await;
            continue;
        };
        let zones = zones.clone();
        tokio::spawn(async move {
            let _place = place;
            let _ = converse(stream, from.ip(), zones).await;
        });
    }
}

/// Answers one connection's queries, each with its length in front, until it falls silent.
async fn converse(mut stream: TcpStream, from: IpAddr, zones: Current) -> io::Result<()> {
    loop {
        let query = tokio::time::timeout(SILENT, async {
            let mut query = vec![0; usize::from(stream.read_u16().await?)];
            stream.read_exact(&mut query).await?;
            io::Result::Ok(query)
        });
        let query = query.await??;
        let answer = zones.borrow().answer(&query, from);
        let Some(answer) = answer else { return Ok(()) };
        let mut framed = u16::try_from(answer.len()).map_err(io::Error::other)?.to_be_bytes().to_vec();
        framed.extend(answer);
        tokio::time::timeout(SILENT, stream.write_all(&framed)).await??;
    }
}
