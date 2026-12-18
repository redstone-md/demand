//! Where one bridged server's traffic goes, as control last described it.

use std::io;
use std::time::Duration;

use demand_protocol::v1::{BridgeGame, BridgeSpec, BridgeState, bridge_spec};
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::TcpStream;

use super::tunnel::TunnelHub;

/// A dial that takes longer than this is a host that is not there.
const DIAL_TIMEOUT: Duration = Duration::from_secs(5);

/// A byte stream to the game: a TCP connection or a tunnel stream.
pub trait Io: AsyncRead + AsyncWrite + Unpin + Send {}

impl<T: AsyncRead + AsyncWrite + Unpin + Send> Io for T {}

/// How the bridge reaches the game host.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Upstream {
    /// The host's `host:port`.
    Direct(String),
    /// The host dials in; only this certificate may serve the server.
    Tunnel { host_sha256: String },
    /// Control knows no way yet, for example while the host machine is offline.
    Unknown,
}

/// One server's route: what to do with a player who arrives now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Route {
    pub server_id: String,
    pub state: BridgeState,
    pub game: BridgeGame,
    pub upstream: Upstream,
}

impl Route {
    pub fn of(spec: &BridgeSpec) -> Self {
        let upstream = match &spec.upstream {
            Some(bridge_spec::Upstream::Direct(direct)) if !direct.host.is_empty() => {
                Upstream::Direct(join_host_port(&direct.host, direct.port))
            }
            Some(bridge_spec::Upstream::Tunnel(tunnel)) => {
                Upstream::Tunnel { host_sha256: tunnel.host_certificate_sha256.clone() }
            }
            _ => Upstream::Unknown,
        };
        Self { server_id: spec.server_id.clone(), state: spec.state(), game: spec.game(), upstream }
    }

    /// Opens a stream to the game.
    pub async fn dial(&self, hub: &TunnelHub) -> io::Result<Box<dyn Io>> {
        match &self.upstream {
            Upstream::Direct(address) => {
                let stream = tokio::time::timeout(DIAL_TIMEOUT, TcpStream::connect(address.as_str()))
                    .await
                    .map_err(|_| io::Error::from(io::ErrorKind::TimedOut))??;
                stream.set_nodelay(true)?;
                Ok(Box::new(stream))
            }
            Upstream::Tunnel { .. } => Ok(Box::new(hub.open(&self.server_id).await?)),
            Upstream::Unknown => Err(io::Error::new(io::ErrorKind::NotConnected, "no upstream for this server")),
        }
    }
}

/// `host:port`, with brackets around an IPv6 address.
pub fn join_host_port(host: &str, port: u32) -> String {
    if host.contains(':') && !host.starts_with('[') { format!("[{host}]:{port}") } else { format!("{host}:{port}") }
}
