//! The entrance on the machine and server pages: the switch of a machine, and a server's address there.

use voltrs::prelude::*;

use super::join::java;
use crate::access::domain::Capability;
use crate::app::Notice;
use crate::auth::presentation::guards::{current_actor, signed_in};
use crate::bridges::Bridges;
use crate::bridges::application::Front;
use crate::bridges::domain::PLAYERS_FROM;
use crate::machines::Machines;
use crate::machines::domain::{ConsoleEvent, Machine};
use crate::mail::Lang;
use crate::servers::domain::{PublicAddress, Server};
use crate::servers::presentation::access::{audit, server_for};

/// The machine as the owner's entrance.
#[model]
pub struct EntranceView {
    /// New servers get their address here.
    pub open: bool,
    /// Nobody chose it: it is open because it runs beside the panel.
    pub automatic: bool,
    /// What players connect to; `None` while the machine never connected.
    pub host: Option<String>,
    /// The name the owner typed for it.
    pub public_host: Option<String>,
    /// How many servers have their address here.
    pub servers: u32,
    /// The first port servers get.
    pub first_port: u16,
    /// Game machines dial this port.
    pub tunnel_port: u16,
}

impl EntranceView {
    /// `None` for a cloud machine, which cannot be one.
    pub async fn of(ctx: &Ctx, machine: &Machine) -> Result<Option<Self>> {
        if ctx.state::<Machines>().service.is_cloud(&machine.id).await? {
            return Ok(None);
        }
        let service = &ctx.state::<Bridges>().service;
        let known = service.entrance(&machine.id).await?;
        let open = service.entrance_of(&machine.owner_id).await?.is_some_and(|entrance| entrance.id == machine.id);
        Ok(Some(Self {
            open,
            automatic: open && known.is_none(),
            host: service.entrance_host(&machine.id).await?,
            public_host: known.and_then(|entrance| entrance.public_host),
            servers: u32::try_from(service.fronts(&machine.id).await?).unwrap_or(u32::MAX),
            first_port: PLAYERS_FROM,
            tunnel_port: service.tunnel_port(),
        }))
    }
}

/// A server's address at the entrance: the one it has, or the one it would get.
#[model]
pub struct EntranceOffer {
    /// The name of the entrance.
    pub machine: String,
    pub address: PublicAddress,
    pub used: bool,
}

impl EntranceOffer {
    pub async fn of(ctx: &Ctx, server: &Server) -> Result<Option<Self>> {
        let service = &ctx.state::<Bridges>().service;
        let machines = &ctx.state::<Machines>().service;
        let used = service.get(&server.id).await?.filter(|bridge| bridge.entrance);
        let entrance = match &used {
            Some(bridge) => machines.get(&bridge.machine_id).await?,
            None => service.entrance_of(&server.owner_id).await?,
        };
        let Some(entrance) = entrance else { return Ok(None) };
        let port = match &used {
            Some(bridge) => bridge.port,
            None => service.entrance_port(server, &entrance.id).await?,
        };
        let host = service.entrance_host(&entrance.id).await?;
        let address = PublicAddress { host, port, bridged: true };
        Ok(Some(Self { machine: entrance.name, address, used: used.is_some() }))
    }
}

#[model]
pub struct SetMachineEntrance {
    pub id: String,
    /// "on" or empty.
    #[serde(default)]
    pub on: String,
    #[serde(default)]
    pub public_host: String,
}

#[action(guard = signed_in)]
async fn set_machine_entrance(ctx: Ctx, input: SetMachineEntrance) -> Result<Notice> {
    let machine = ctx.state::<Machines>().service.authorize(&current_actor(&ctx)?, &input.id).await?.machine;
    let on = input.on == "on";
    ctx.state::<Bridges>().service.set_entrance(&machine, on, &input.public_host).await?;
    ctx.revalidate_prefix("/machines");
    ctx.revalidate_prefix("/servers");
    let message = if on { "This machine is the entrance now." } else { "New servers no longer get an address here." };
    Ok(Notice { message: message.into() })
}

#[model]
pub struct SetServerEntrance {
    pub id: String,
    /// "on" or empty.
    #[serde(default)]
    pub on: String,
}

#[action(guard = signed_in)]
async fn set_server_entrance(ctx: Ctx, input: SetServerEntrance) -> Result<Notice> {
    let server = server_for(&ctx, &input.id, Capability::ServerSettings).await?;
    let service = &ctx.state::<Bridges>().service;
    let on = input.on == "on";
    if on {
        service.move_to_entrance(&server, front(&ctx, &server, true).await?).await?;
    } else {
        service.leave_entrance(&server).await?;
    }
    audit(&ctx, &server, ConsoleEvent::Settings, "bridge");
    crate::domains::presentation::refresh_later(&ctx, &server.id);
    ctx.revalidate_prefix(&format!("/servers/{}", server.id));
    ctx.revalidate_prefix("/machines");
    let message = if on { "Players use the entrance now." } else { "Players use the server's machine again." };
    Ok(Notice { message: message.into() })
}

/// Gives a new server its address at the owner's entrance. The server is there either way: its owner can do it
/// again under Address.
pub async fn give_address(ctx: &Ctx, server: &Server, wakes: bool) {
    let given = async { ctx.state::<Bridges>().service.front(server, front(ctx, server, wakes).await?).await };
    if let Err(error) = given.await {
        voltrs::log::warn(&format!("server {}: no address at the entrance: {}", server.id, error.message()));
    }
}

/// What the server gets there; players read the language of the page it was asked for on.
async fn front(ctx: &Ctx, server: &Server, wakes: bool) -> Result<Front> {
    Ok(Front { java: java(ctx, server).await?, wakes, language: Lang::from_locale(ctx.locale()) })
}
