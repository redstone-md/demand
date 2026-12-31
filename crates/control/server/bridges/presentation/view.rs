//! What the server pages show of a bridge.

use voltrs::prelude::*;

use super::entrance::EntranceOffer;
use super::extra::ExtraBridgeView;
use super::join::java;
use super::machines::BridgeMachine;
use super::waiting_room::WaitingRoomPanel;
use super::wake_list::WakeListPanel;
use crate::access::domain::Actor;
use crate::bridges::Bridges;
use crate::bridges::application::JoinStart;
use crate::bridges::domain::{Bridge, BridgeTransport, MAX_EXTRA, MAX_LINKS};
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
    /// The language players read while the server does not run: `en` or `ru`.
    pub language: String,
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
            language: bridge.language.code().into(),
        }
    }
}

/// The Bridge section of a server's settings.
#[model]
pub struct BridgePanel {
    /// `None` while the server has no bridge, which is the default.
    pub bridge: Option<BridgeView>,
    /// Further ways in, on other machines.
    pub extras: Vec<ExtraBridgeView>,
    pub max_extras: usize,
    /// What the form offers; empty for those who cannot change it.
    pub machines: Vec<BridgeMachine>,
    /// The server's lasting address, or the one it could have; `None` while there is no entrance.
    pub entrance: Option<EntranceOffer>,
    /// Where players connect: the bridge, else the server's machine.
    pub address: Option<PublicAddress>,
    /// The port a bridge opens for game machines to dial.
    pub tunnel_port: u16,
    /// The most links the form offers.
    pub max_links: u8,
    /// Whether a player's join starts the server.
    pub join_start: JoinStart,
    /// The port turning that on would open; `None` where it cannot be.
    pub join_port: Option<u16>,
    /// The server runs because a player joined.
    pub started_by_join: bool,
    /// `None` when nobody waits for the server.
    pub waiting_room: Option<WaitingRoomPanel>,
    /// `None` when no join starts the server, or its game does not say who joins.
    pub wake_list: Option<WakeListPanel>,
}

impl BridgePanel {
    pub async fn of(ctx: &Ctx, actor: &Actor, server: &Server) -> Result<Self> {
        let service = &ctx.state::<Bridges>().service;
        let bridge = service.get(&server.id).await?;
        let choices = BridgeMachine::choices(ctx, actor, server, bridge.as_ref()).await?;
        let machines = &ctx.state::<Machines>().service;
        let address = ctx.state::<Servers>().service.public_address(server, machines).await?;
        let join_start = service.join_start(server, java(ctx, server).await?).await?;
        let join_port = match join_start {
            JoinStart::Off => service.join_port(server).await?,
            _ => None,
        };
        Ok(Self {
            bridge: bridge.map(BridgeView::from),
            extras: ExtraBridgeView::list(ctx, server).await?,
            max_extras: MAX_EXTRA,
            machines: choices,
            entrance: EntranceOffer::of(ctx, server).await?,
            address,
            tunnel_port: service.tunnel_port(),
            max_links: MAX_LINKS,
            join_start,
            join_port,
            started_by_join: service.started_by_join(&server.id),
            waiting_room: WaitingRoomPanel::of(ctx, server).await?,
            wake_list: WakeListPanel::of(ctx, server).await?,
        })
    }
}
