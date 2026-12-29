//! The Start, Stop, Restart and Kill buttons of a server.

use voltrs::prelude::*;

use super::access::server_for;
use crate::access::domain::Capability;
use crate::app::Notice;
use crate::auth::presentation::guards::{current_actor, signed_in};
use crate::bridges::Bridges;
use crate::jobs::Jobs;
use crate::lifecycle::Lifecycle;
use crate::machines::Machines;
use crate::machines::domain::{ConsoleEvent, RunPhase};
use crate::room::Room;
use crate::room::application::{Launch, Started, Starter};
use crate::room::presentation::hint::visible_names;
use crate::servers::Servers;
use crate::servers::domain::Server;

#[model]
#[derive(Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Power {
    Start,
    /// The egg's stop command, then a kill after a grace period. A server that starts from its backup gives
    /// its cloud machine back too, as when nobody plays.
    Stop,
    /// Ends the process at once; unsaved progress is lost.
    Kill,
    /// Stop, then start again by itself; Minecraft players wait at the bridge meanwhile.
    Restart,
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
    let room = &ctx.state::<Room>().service;
    let actor = current_actor(&ctx)?;
    let viewer = actor.user.clone();
    // Whatever is decided here replaces an automatic restart on its way.
    let restarts = &ctx.state::<Lifecycle>().restarts;
    if input.action == Power::Restart && restarts.pending(&server.id) {
        return Err(Error::conflict("This server is already restarting."));
    }
    let waiting = restarts.view(&server.id).is_some_and(|restart| restart.pending);
    restarts.cancel(&server.id);
    ctx.state::<Jobs>().service.decided(&server.id).await;
    if waiting && input.action != Power::Start {
        ctx.state::<Bridges>().service.owner_decided(&server.id);
        ctx.revalidate_path(&format!("/servers/{}", server.id));
        return Ok(Notice { message: "The automatic restart was cancelled.".into() });
    }
    let (message, event) = match input.action {
        Power::Start => {
            let by = Starter { name: viewer.name, actor: Some(actor), create_machine: false, restart: None };
            let started = room.start(&server, by).await?;
            ctx.state::<Bridges>().service.owner_decided(&server.id);
            ctx.revalidate_path(&format!("/servers/{}", server.id));
            return Ok(Notice { message: started_message(&ctx, &server, started).await? });
        }
        Power::Stop | Power::Kill if room.cancel(&server.id) => {
            ctx.state::<Bridges>().service.owner_decided(&server.id);
            ctx.revalidate_path(&format!("/servers/{}", server.id));
            return Ok(Notice { message: "The start was called off.".into() });
        }
        Power::Restart => {
            let run = service.run(&server, machines).await?;
            if !run.is_some_and(|run| matches!(run.phase, RunPhase::Online | RunPhase::Starting)) {
                return Err(Error::bad_request("The server does not run; start it instead."));
            }
            restarts.again(
                server.clone(),
                Starter { name: viewer.name, actor: Some(actor), create_machine: false, restart: None },
            )?;
            ctx.revalidate_path(&format!("/servers/{}", server.id));
            return Ok(Notice { message: "Restarting.".into() });
        }
        Power::Stop if ctx.state::<Lifecycle>().ondemand.gives_back(&server).await? => {
            ctx.state::<Lifecycle>().ondemand.release(&server).await?;
            ("Stopping. After the backup its cloud machine is deleted.", ConsoleEvent::Stop)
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
        true => format!("Another server goes to sleep to make room for {}.", server.name),
        false => format!("Going to sleep to make room for {}: {}.", server.name, names.join(", ")),
    })
}
