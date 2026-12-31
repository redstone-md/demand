//! Actions that open and close the owner's further ports of a server.

use voltrs::prelude::*;

use super::access::{audit, server_for};
use crate::access::domain::Capability;
use crate::app::Notice;
use crate::auth::presentation::guards::signed_in;
use crate::bridges::Bridges;
use crate::machines::domain::ConsoleEvent;
use crate::servers::Servers;
use crate::servers::domain::Server;

#[model]
pub struct AddServerPort {
    pub id: String,
    /// The number players and the mod use, on the server's machine and its bridges alike.
    pub port: String,
    /// What it is for.
    pub name: String,
}

/// Opens one more port of the server for TCP and UDP. The game gets it at its next start, the bridges at once.
#[action(guard = signed_in)]
async fn add_server_port(ctx: Ctx, input: AddServerPort) -> Result<Notice> {
    let server = server_for(&ctx, &input.id, Capability::ServerSettings).await?;
    let service = &ctx.state::<Servers>().service;
    let server = service.with_port(&server, &input.port, &input.name).await?;
    let port = input.port.trim().parse().unwrap_or_default();
    ctx.state::<Bridges>().service.check_carries(&server, port).await?;
    save(&ctx, server).await
}

#[model]
pub struct RemoveServerPort {
    pub id: String,
    pub port: u16,
}

#[action(guard = signed_in)]
async fn remove_server_port(ctx: Ctx, input: RemoveServerPort) -> Result<Notice> {
    let server = server_for(&ctx, &input.id, Capability::ServerSettings).await?;
    let server = ctx.state::<Servers>().service.without_port(&server, input.port)?;
    save(&ctx, server).await
}

async fn save(ctx: &Ctx, server: Server) -> Result<Notice> {
    let server = ctx.state::<Servers>().service.save_ports(server).await?;
    ctx.state::<Bridges>().service.server_changed(&server.id, None).await?;
    audit(ctx, &server, ConsoleEvent::Settings, "ports");
    for tab in ["", "/settings"] {
        ctx.revalidate_path(&format!("/servers/{}{tab}", server.id));
    }
    Ok(Notice { message: "Saved.".into() })
}
