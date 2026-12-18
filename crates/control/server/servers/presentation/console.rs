//! The console tab: its loader, the action the browser polls for new lines, and the command form.

use voltrs::prelude::*;

use super::access::server_for;
use super::pages::{ServerDetailPage, detail};
use super::view::PlayersView;
use crate::access::domain::Capability;
use crate::app::Notice;
use crate::auth::presentation::guards::{current_user, signed_in};
use crate::lifecycle::Lifecycle;
use crate::machines::Machines;
use crate::machines::domain::{ConsoleLine, ServerRun};
use crate::servers::Servers;

#[loader("/servers/[id]/console", guard = signed_in)]
async fn console(ctx: Ctx) -> Result<ServerDetailPage> {
    detail(&ctx, Capability::ServerConsole).await
}

/// Where the browser's console stopped: the session and next line of the last answer.
#[model]
pub struct ReadConsole {
    pub id: String,
    pub session: Option<u64>,
    pub next: Option<u64>,
}

#[model]
pub struct ConsoleView {
    /// Whether the machine is connected; without it there is no console.
    pub online: bool,
    pub session: u64,
    pub next: u64,
    pub lines: Vec<ConsoleLine>,
    /// The lines replace those shown instead of following them.
    pub reset: bool,
    /// Unix milliseconds since the server has been online; `None` while it is not.
    pub online_since: Option<i64>,
    /// Unix milliseconds of the machine's last report; `None` while it is offline.
    pub contact_at: Option<i64>,
    /// Where the server is now, so the page can follow a start or a stop.
    pub run: Option<ServerRun>,
    /// The agent's player count; `None` while unknown.
    pub players: Option<PlayersView>,
}

#[model]
pub struct SendConsole {
    pub id: String,
    pub command: String,
}

#[action(guard = signed_in)]
async fn read_console(ctx: Ctx, input: ReadConsole) -> Result<ConsoleView> {
    let service = &ctx.state::<Servers>().service;
    let machines = &ctx.state::<Machines>().service;
    let server = server_for(&ctx, &input.id, Capability::ServerConsole).await?;
    let after = input.session.zip(input.next);
    let run = service.run(&server, machines).await?;
    let players = PlayersView::of(&server, machines, &ctx.state::<Lifecycle>().idle);
    Ok(match service.console(&server, machines, after) {
        Some(slice) => ConsoleView {
            online: true,
            session: slice.session,
            next: slice.next,
            lines: slice.lines,
            reset: slice.reset,
            online_since: slice.online_since,
            contact_at: slice.contact_at,
            run,
            players,
        },
        None => ConsoleView {
            online: false,
            session: 0,
            next: 0,
            lines: Vec::new(),
            reset: true,
            online_since: None,
            contact_at: None,
            run,
            players,
        },
    })
}

#[action(guard = signed_in)]
async fn send_console(ctx: Ctx, input: SendConsole) -> Result<Notice> {
    let service = &ctx.state::<Servers>().service;
    let viewer = current_user(&ctx)?;
    let server = server_for(&ctx, &input.id, Capability::ServerConsole).await?;
    service.command(&server, &input.command, &viewer.name, &ctx.state::<Machines>().service).await?;
    Ok(Notice { message: "Sent.".into() })
}
