//! Where players connect to a server, and the bridges that can stand in front of it.

use std::collections::HashSet;

use async_trait::async_trait;
use voltrs::prelude::*;

use super::Server;

/// The address players type to reach a server.
#[model]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PublicAddress {
    /// An IP address or host name; `None` while it is not known, such as when the machine is offline.
    pub host: Option<String>,
    pub port: u16,
    /// Players reach the server through a bridge, whose address stays when the game's machine changes.
    pub bridged: bool,
}

impl PublicAddress {
    /// `host:port`, with brackets around an IPv6 address; `None` while the host is not known.
    pub fn joined(&self) -> Option<String> {
        let host = self.host.as_deref()?;
        let port = self.port;
        Some(if host.contains(':') && !host.starts_with('[') {
            format!("[{host}]:{port}")
        } else {
            format!("{host}:{port}")
        })
    }
}

/// What the servers module needs to know about bridges, implemented by the bridges module.
#[async_trait]
pub trait BridgeDirectory: Send + Sync {
    /// The address of the server's bridge; `None` when it has none.
    async fn bridge_address(&self, server: &Server) -> Result<Option<PublicAddress>>;
    /// The ports bridges hold at `machine_id`, without the ones `server` may share there.
    async fn bridge_ports(&self, machine_id: &str, server: Option<&Server>) -> Result<Vec<u16>>;
    /// The ports in use at the owner's entrance, by addresses there and by games; none without one.
    async fn entrance_ports(&self, owner_id: &str) -> Result<HashSet<u16>>;
    /// The ports of the server that a bridge on its own machine answers on, so its container must not.
    async fn fronted_ports(&self, server: &Server) -> Result<Vec<u16>>;
    /// Whether the server's bridge is on another machine and its agent can connect the server to Steam.
    async fn leads_out(&self, server: &Server) -> Result<bool>;
}
