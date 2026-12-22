//! Starting a server from its copy, deciding about files set aside, and how copies are made.

use voltrs::prelude::*;

use crate::access::domain::Capability;
use crate::app::Notice;
use crate::auth::presentation::guards::{current_actor, signed_in};
use crate::bridges::Bridges;
use crate::machines::domain::ConsoleEvent;
use crate::moves::Moves;
use crate::room::Room;
use crate::room::application::Starter;
use crate::servers::Servers;
use crate::servers::domain::Server;
use crate::servers::presentation::access::{audit, server_for};

#[model]
pub struct ResumeServer {
    pub id: String,
}

/// Starts a server from its latest copy while its machine is off. Going back in time is a decision about its
/// files, so pressing Start alone is not enough of a right.
#[action(guard = signed_in)]
async fn resume_server(ctx: Ctx, input: ResumeServer) -> Result<Notice> {
    let server = server_for(&ctx, &input.id, Capability::ServerPower).await?;
    server_for(&ctx, &input.id, Capability::ServerSettings).await?;
    let moves = &ctx.state::<Moves>().service;
    let offer = moves.offer(&server).await?.ok_or_else(|| {
        Error::conflict("Its machine is back, or there is no copy to start from. Start the server as usual.")
    })?;
    let server = match &offer.copy {
        Some(copy) => {
            let claim = ctx.state::<Servers>().service.claim_wake(&server.id);
            let _claim = claim.ok_or_else(|| Error::conflict("This server is already being started."))?;
            moves.go_on(&server, copy).await?
        }
        None => {
            moves.permit(&server.id);
            server
        }
    };
    let actor = current_actor(&ctx)?;
    let by = Starter { name: actor.user.name.clone(), actor: Some(actor), create_machine: false, restart: None };
    ctx.state::<Room>().service.start(&server, by).await?;
    ctx.state::<Bridges>().service.owner_decided(&server.id);
    ctx.revalidate_path(&format!("/servers/{}", server.id));
    Ok(Notice { message: "Starting from the copy.".into() })
}

#[model]
pub struct AsideFiles {
    pub id: String,
    pub machine_id: String,
}

/// Goes back to the files a machine kept while it was gone. What the server has now is kept there in turn.
#[action(guard = signed_in)]
async fn use_aside_files(ctx: Ctx, input: AsideFiles) -> Result<Notice> {
    let server = server_for(&ctx, &input.id, Capability::ServerSettings).await?;
    ctx.state::<Moves>().service.use_aside(&server, &input.machine_id).await?;
    decided(&ctx, &server);
    Ok(Notice { message: "The server uses those files from its next start. The others are kept.".into() })
}

/// Deletes them for good.
#[action(guard = signed_in)]
async fn delete_aside_files(ctx: Ctx, input: AsideFiles) -> Result<Notice> {
    let server = server_for(&ctx, &input.id, Capability::ServerSettings).await?;
    ctx.state::<Moves>().service.delete_aside(&server.id, &input.machine_id).await?;
    decided(&ctx, &server);
    Ok(Notice { message: "Deleted.".into() })
}

#[model]
pub struct SaveCopies {
    pub id: String,
    /// `on` to go on from an older copy without asking.
    pub alone: Option<String>,
    pub copy_minutes: u32,
}

#[action(guard = signed_in)]
async fn save_copies(ctx: Ctx, input: SaveCopies) -> Result<Notice> {
    let server = server_for(&ctx, &input.id, Capability::ServerSettings).await?;
    let alone = input.alone.as_deref() == Some("on");
    ctx.state::<Moves>().service.set_preferences(&server.id, alone, input.copy_minutes).await?;
    decided(&ctx, &server);
    // Whether a player's join may start it can have changed.
    ctx.state::<Bridges>().service.server_changed(&server.id, None).await?;
    Ok(Notice { message: "Saved.".into() })
}

fn decided(ctx: &Ctx, server: &Server) {
    audit(ctx, server, ConsoleEvent::Settings, "copies");
    ctx.revalidate_path(&format!("/servers/{}", server.id));
}
