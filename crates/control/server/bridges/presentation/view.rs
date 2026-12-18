//! What the server pages show of a bridge.

use voltrs::prelude::*;

use crate::bridges::Bridges;
use crate::bridges::domain::{Bridge, BridgeTransport, MAX_LINKS};
use crate::machines::Machines;
use crate::servers::Servers;
use crate::servers::domain::{PublicAddress, Server};

/// A server's bridge as stored.
#[model]
pub struct BridgeView {
    pub machine_id: String,
    pub port: u16,
    pub transport: BridgeTransport,
    pub links: u8,
    pub proxy_protocol: bool,
    pub create_machine: bool,
    pub public_host: Option<String>,
}

impl From<Bridge> for BridgeView {
    fn from(bridge: Bridge) -> Self {
        Self {
            machine_id: bridge.machine_id,
            port: bridge.port,
            transport: bridge.transport,
            links: bridge.links,
            proxy_protocol: bridge.proxy_protocol,
            create_machine: bridge.create_machine,
            public_host: bridge.public_host,
        }
    }
}

/// The Bridge section of a server's settings.
#[model]
pub struct BridgePanel {
    /// `None` while the server has no bridge, which is the default.
    pub bridge: Option<BridgeView>,
    /// Where players connect: the bridge, else the server's machine.
    pub address: Option<PublicAddress>,
    /// The port a bridge opens for game machines to dial.
    pub tunnel_port: u16,
    /// The most links the form offers.
    pub max_links: u8,
}

impl BridgePanel {
    pub async fn of(ctx: &Ctx, server: &Server) -> Result<Self> {
        let service = &ctx.state::<Bridges>().service;
        let bridge = service.get(&server.id).await?.map(BridgeView::from);
        let machines = &ctx.state::<Machines>().service;
        let address = ctx.state::<Servers>().service.public_address(server, machines).await?;
        Ok(Self { bridge, address, tunnel_port: service.tunnel_port(), max_links: MAX_LINKS })
    }
}
