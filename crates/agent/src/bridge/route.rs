//! Where one bridged server's traffic goes, as control last described it.

use std::io;
use std::net::SocketAddr;
use std::time::Duration;

use demand_protocol::v1::{BridgeGame, BridgeSpec, BridgeState, bridge_spec};
use tokio::io::{AsyncRead, AsyncWrite, AsyncWriteExt};
use tokio::net::TcpStream;

use super::link::LinkHub;
use super::link::wire::Opening;
use super::proxy::{self, Transport};

/// A dial that takes longer than this is a game that is not there.
const DIAL_TIMEOUT: Duration = Duration::from_secs(5);

/// A byte stream to the game: a loopback connection or a stream on a link.
pub trait Io: AsyncRead + AsyncWrite + Unpin + Send {}

impl<T: AsyncRead + AsyncWrite + Unpin + Send> Io for T {}

/// How the bridge reaches the game.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Upstream {
    /// The game runs on this machine.
    Loopback { port: u16, proxy_protocol: bool },
    /// Over the links of the game machine with this certificate.
    Link { host_sha256: String },
    /// Control knows no way yet, for example while the server has no machine.
    Unknown,
}

/// One server's route: what to do with a player who arrives now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Route {
    pub server_id: String,
    pub state: BridgeState,
    pub game: BridgeGame,
    pub upstream: Upstream,
    /// About how long a start takes now; above 1, such as while a machine is created, generic games are
    /// dropped instead of held.
    pub starting_minutes: u32,
}

/// The real player behind a connection: their address and the bridge address they reached.
#[derive(Clone, Copy, Debug)]
pub struct Peers {
    pub player: SocketAddr,
    pub bridge: SocketAddr,
}

impl Peers {
    /// The PROXY header for this player; the agent's own connections get a LOCAL one.
    pub fn header(peers: Option<Self>, transport: Transport) -> Vec<u8> {
        match peers {
            Some(peers) => proxy::proxied(peers.player, peers.bridge, transport),
            None => proxy::local(),
        }
    }
}

impl Route {
    pub fn of(spec: &BridgeSpec) -> Self {
        let upstream = match &spec.upstream {
            Some(bridge_spec::Upstream::Loopback(loopback)) => match u16::try_from(loopback.port) {
                Ok(port) if port > 0 => Upstream::Loopback { port, proxy_protocol: loopback.proxy_protocol },
                _ => Upstream::Unknown,
            },
            Some(bridge_spec::Upstream::Tunnel(tunnel)) if !tunnel.host_certificate_sha256.is_empty() => {
                Upstream::Link { host_sha256: tunnel.host_certificate_sha256.clone() }
            }
            // The bridge no longer dials game machines, so a direct upstream from an older control is unusable.
            _ => Upstream::Unknown,
        };
        Self {
            server_id: spec.server_id.clone(),
            state: spec.state(),
            game: spec.game(),
            upstream,
            starting_minutes: spec.starting_minutes,
        }
    }

    /// Opens a TCP stream to the game for a player, or for the agent itself when `peers` is `None`.
    pub async fn dial(&self, hub: &LinkHub, peers: Option<Peers>) -> io::Result<Box<dyn Io>> {
        let header = Peers::header(peers, Transport::Stream);
        match &self.upstream {
            Upstream::Loopback { port, proxy_protocol } => {
                let mut stream = tokio::time::timeout(DIAL_TIMEOUT, TcpStream::connect(("127.0.0.1", *port)))
                    .await
                    .map_err(|_| io::Error::from(io::ErrorKind::TimedOut))??;
                stream.set_nodelay(true)?;
                if *proxy_protocol {
                    stream.write_all(&header).await?;
                }
                Ok(Box::new(stream))
            }
            Upstream::Link { host_sha256 } => {
                let opening =
                    Opening { transport: Transport::Stream, server_id: self.server_id.clone(), proxy_header: header };
                Ok(Box::new(hub.open(host_sha256, &opening).await?))
            }
            Upstream::Unknown => Err(io::Error::new(io::ErrorKind::NotConnected, "no upstream for this server")),
        }
    }
}
