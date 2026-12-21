//! The Start, Stop and Kill buttons of a server.

use voltrs::prelude::*;

use super::access::server_for;
use crate::access::domain::Capability;
use crate::app::Notice;
use crate::auth::presentation::guards::{current_actor, signed_in};
use crate::bridges::Bridges;
use crate::libraries::Libraries;
use crate::libraries::application::{Launch, Started, Starter};
use crate::libraries::presentation::view::visible_names;
use crate::lifecycle::Lifecycle;
use crate::machines::Machines;
use crate::machines::domain::ConsoleEvent;
use crate::servers::Servers;
use crate::servers::domain::Server;

#[model]
#[derive(Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Power {
    Start,
    /// The egg's stop command, then a kill after a grace period.
    Stop,
    /// Ends the process at once; unsaved progress is lost.
    Kill,
}

#[model]
pub struct PowerServer {
    pub id: String,
    pub action: Power,
}

#[action(guard = signed_in)]
async fn power_server(ctx: Ctx, input: PowerServer) -> Result<Notice> {
    let server = server_for(&ctx, &input.id, Capability::ServerPower).await?;
    let service = &ctx.state::<Servers>().service;
    let machines = &ctx.state::<Machines>().service;
    let libraries = &ctx.state::<Libraries>().service;
    let actor = current_actor(&ctx)?;
    let viewer = actor.user.clone();
    // Whatever is decided here replaces an automatic restart on its way.
    let restarts = &ctx.state::<Lifecycle>().restarts;
    let waiting = restarts.view(&server.id).is_some_and(|restart| restart.pending);
    restarts.cancel(&server.id);
    if waiting && input.action != Power::Start {
        ctx.state::<Bridges>().service.owner_decided(&server.id);
        ctx.revalidate_path(&format!("/servers/{}", server.id));
        return Ok(Notice { message: "The automatic restart was cancelled.".into() });
    }
    let (message, event) = match input.action {
        Power::Start => {
            let by = Starter { name: viewer.name, actor: Some(actor), create_machine: false, restart: None };
            let started = libraries.start(&server, by).await?;
            ctx.state::<Bridges>().service.owner_decided(&server.id);
            ctx.revalidate_path(&format!("/servers/{}", server.id));
            return Ok(Notice { message: started_message(&ctx, &server, started).await? });
        }
        Power::Stop | Power::Kill if libraries.cancel(&server.id) => {
            ctx.state::<Bridges>().service.owner_decided(&server.id);
            ctx.revalidate_path(&format!("/servers/{}", server.id));
            return Ok(Notice { message: "The start was called off.".into() });
        }
        Power::Stop => {
            service.stop(&server, false, machines).await?;
            ("Stopping.", ConsoleEvent::Stop)
        }
        Power::Kill => {
            service.stop(&server, true, machines).await?;
            ("Killed.", ConsoleEvent::Kill)
        }
    };
    ctx.state::<Bridges>().service.owner_decided(&server.id);
    service.note(&server, machines, event, &viewer.name);
    ctx.revalidate_path(&format!("/servers/{}", server.id));
    Ok(Notice { message: message.into() })
}

/// What the person who pressed Start reads: at once, on a new machine, or after others stop.
async fn started_message(ctx: &Ctx, server: &Server, started: Started) -> Result<String> {
    let leaving = match started {
        Started::Now(Launch::Started) => return Ok("Starting.".into()),
        Started::Now(Launch::Waking) => {
            return Ok("Preparing a machine; the server starts as soon as it is ready.".into());
        }
        Started::AfterStopping(leaving) => leaving,
    };
    let names = visible_names(ctx, &leaving).await?;
    Ok(match names.is_empty() {
        true => format!("Stopping another server, then starting {}.", server.name),
        false => format!("Stopping {}, then starting {}.", names.join(", "), server.name),
    })
}
