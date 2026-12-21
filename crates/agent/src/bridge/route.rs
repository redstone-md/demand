//! Where one bridged server's traffic goes, as control last described it.

use std::io;
use std::net::SocketAddr;
use std::time::{Duration, Instant};

use demand_protocol::v1::{BridgeGame, BridgeSpec, BridgeState, bridge_spec};
use tokio::io::{AsyncRead, AsyncWrite, AsyncWriteExt};
use tokio::net::TcpStream;

use super::link::LinkHub;
use super::link::wire::Opening;
use super::minecraft::{Language, Moment, Notice};
use super::proxy::{self, Transport};

/// A dial that takes longer than this is a game that is not there.
const DIAL_TIMEOUT: Duration = Duration::from_secs(5);
/// How long a generic client is held open while its server starts; most clients give up sooner.
pub const START_WAIT: Duration = Duration::from_secs(120);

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
    /// How long a start usually takes; 0 until control measured one.
    pub start_seconds: u32,
    /// When the start in flight began, on this machine's clock.
    pub start_began: Instant,
    /// The server's name, for players who have not seen its MOTD.
    pub name: String,
    pub language: Language,
    /// The server stops, or a backup or restore runs: a join starts it afterwards.
    pub saving: bool,
    pub start_queued: bool,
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
            start_seconds: spec.start_seconds,
            start_began: Instant::now()
                .checked_sub(Duration::from_secs(spec.start_elapsed_seconds.into()))
                .unwrap_or_else(Instant::now),
            name: spec.name.clone(),
            language: Language::of(&spec.language),
            saving: spec.saving,
            start_queued: spec.start_queued,
        }
    }

    /// What Minecraft players read while the server does not run.
    pub fn notice(&self) -> Notice {
        let elapsed = self.elapsed();
        // An older control plane sends only the minutes left.
        let expected = match self.start_seconds {
            0 if self.starting_minutes > 1 => self.starting_minutes.saturating_mul(60),
            seconds => seconds,
        };
        let moment = match self.state {
            BridgeState::Starting => Moment::Starting { elapsed, expected },
            _ if self.saving => Moment::Saving { queued: self.start_queued },
            _ => Moment::Sleeping { expected },
        };
        Notice { language: self.language, moment }
    }

    /// Whether a start now outlasts the patience of a client held open, such as while a machine is created.
    pub fn starts_slowly(&self) -> bool {
        if self.start_seconds == 0 {
            return self.starting_minutes > 1;
        }
        let elapsed = if self.state == BridgeState::Starting { self.elapsed() } else { 0 };
        u64::from(self.start_seconds.saturating_sub(elapsed)) > START_WAIT.as_secs()
    }

    fn elapsed(&self) -> u32 {
        u32::try_from(self.start_began.elapsed().as_secs()).unwrap_or(u32::MAX)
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
