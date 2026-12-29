//! "Start when a player joins": the switch of the server pages, and its box in the create and settings forms.

use demand_eggs::Egg;
use voltrs::prelude::*;

use crate::access::domain::Capability;
use crate::app::Notice;
use crate::auth::presentation::guards::signed_in;
use crate::bridges::Bridges;
use crate::bridges::application::JoinStart;
use crate::games::Games;
use crate::machines::Machines;
use crate::machines::domain::ConsoleEvent;
use crate::mail::Lang;
use crate::servers::Servers;
use crate::servers::application::{AUTO_MACHINE, CLOUD_MACHINE, java_properties};
use crate::servers::domain::Server;
use crate::servers::presentation::access::{audit, server_for};

#[model]
pub struct SetJoinStart {
    pub id: String,
    /// "on" or empty.
    #[serde(default)]
    pub on: String,
}

#[action(guard = signed_in)]
async fn set_join_start(ctx: Ctx, input: SetJoinStart) -> Result<Notice> {
    let server = server_for(&ctx, &input.id, Capability::ServerSettings).await?;
    let on = input.on == "on";
    switch(&ctx, &server, on).await?;
    audit(&ctx, &server, ConsoleEvent::Settings, "bridge");
    crate::domains::presentation::refresh_later(&ctx, &server.id);
    for tab in ["", "/settings"] {
        ctx.revalidate_path(&format!("/servers/{}{tab}", server.id));
    }
    ctx.revalidate_prefix("/machines");
    let message = if on { "Players can start the server now." } else { "Players no longer start the server." };
    Ok(Notice { message: message.into() })
}

/// Turns the switch; players then read the language of the page it was turned on from.
pub async fn switch(ctx: &Ctx, server: &Server, on: bool) -> Result<()> {
    let service = &ctx.state::<Bridges>().service;
    if on && service.join_start(server, java(ctx, server).await?).await? == JoinStart::Unsupported {
        return Err(Error::bad_request("Only Minecraft Java servers have this switch; set up a bridge instead."));
    }
    service.set_join_start(server, on, Lang::from_locale(ctx.locale())).await.map(|_| ())
}

/// Whether players of `server` speak the Minecraft Java protocol.
pub async fn java(ctx: &Ctx, server: &Server) -> Result<bool> {
    let egg = ctx.state::<Games>().catalog.egg(&server.egg_id).await?;
    Ok(egg.is_some_and(|egg| java_properties(&egg).is_some()))
}

/// Where the form puts a new server.
pub struct Place<'a> {
    pub machine: &'a str,
    pub memory: &'a str,
    pub port: &'a str,
}

/// The port players get at a new server, and the one its game takes behind it.
pub struct Front {
    machine_id: String,
    public: u16,
    pub behind: u16,
}

impl Front {
    /// For a new server of `egg` at `place`; `None` where its machine cannot wait for players. Only a machine
    /// can, so an automatic server gets its first one right away.
    pub async fn of(ctx: &Ctx, owner_id: &str, egg: &Egg, place: Place<'_>) -> Result<Option<Self>> {
        let Ok(public) = place.port.trim().parse::<u16>() else { return Ok(None) };
        if java_properties(egg).is_none() {
            return Ok(None);
        }
        let machine_id = match place.machine.trim() {
            AUTO_MACHINE => {
                let machines = &ctx.state::<Machines>().service;
                ctx.state::<Servers>().service.first_home(owner_id, place.memory, machines).await?
            }
            CLOUD_MACHINE => None,
            chosen => Some(chosen.to_owned()),
        };
        let Some(machine_id) = machine_id else { return Ok(None) };
        let behind = ctx.state::<Bridges>().service.port_behind(owner_id, &machine_id, public).await?;
        Ok(behind.map(|behind| Self { machine_id, public, behind }))
    }

    /// Lets `server` wait for players. The server is there either way: its owner can turn the switch on again.
    pub async fn open(self, ctx: &Ctx, server: &Server) {
        let language = Lang::from_locale(ctx.locale());
        let opened = async {
            let server = ctx.state::<Servers>().service.return_home(&server.id, &self.machine_id).await?;
            ctx.state::<Bridges>().service.wait_on(&server, self.public, language).await
        };
        if let Err(error) = opened.await {
            voltrs::log::warn(&format!("server {}: does not wait for players: {}", server.id, error.message()));
        }
    }
}
