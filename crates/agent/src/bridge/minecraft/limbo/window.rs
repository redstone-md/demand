//! Waiting in a window: the client is logged in but not configured, so it needs no world, and mods have nothing
//! to refuse. It shows the progress and is then told to connect again.

use std::io;
use std::time::Duration;

use tokio::io::AsyncWriteExt;
use tokio::net::TcpStream;

use super::room::{destination, idle, log_in};
use super::rooms::Room;
use super::{Limbo, Outcome, Wait, part, text, words};
use crate::bridge::Context;
use crate::bridge::minecraft::Handshake;
use crate::bridge::minecraft::packets::packet;
use crate::bridge::route::Peers;

/// 1.21.6, the first version with such windows.
pub const FIRST: i32 = 771;
const TICK: Duration = Duration::from_secs(1);
/// In ticks. A client gives up after 30 seconds without one.
const KEEP_ALIVE_EVERY: u64 = 10;

/// Packets of the configuration, whose ids are the same in every version since `FIRST`.
mod sent {
    pub const DISCONNECT: i32 = 2;
    pub const KEEP_ALIVE: i32 = 4;
    pub const TRANSFER: i32 = 11;
    pub const SHOW_DIALOG: i32 = 18;
}

pub async fn host(
    mut player: TcpStream,
    hello: Handshake,
    mut wait: Wait,
    limbo: &Limbo,
    context: &Context,
) -> io::Result<()> {
    let room = Room::load(hello.protocol, 0)?;
    log_in(&mut player, &room).await?;
    let outcome = stay(&mut player, &mut wait).await?;
    let last = if outcome == Outcome::Runs && wait.dial(context, None).await.is_ok() {
        limbo.note_sent(&Peers { player: player.peer_addr()?, bridge: player.local_addr()? });
        packet(sent::TRANSFER, &destination(&hello, &room)?)
    } else {
        packet(sent::DISCONNECT, &text::nbt(&words::failed(wait.route().language)))
    };
    player.write_all(&last).await?;
    part(player).await
}

async fn stay(player: &mut TcpStream, wait: &mut Wait) -> io::Result<Outcome> {
    let mut shown = None;
    let mut ticks = 0u64;
    loop {
        let outcome = wait.outcome();
        if outcome != Outcome::Waiting {
            return Ok(outcome);
        }
        let window = words::window(&wait.route());
        if shown.as_ref() != Some(&window) {
            player.write_all(&packet(sent::SHOW_DIALOG, &text::nbt(&window))).await?;
            shown = Some(window);
        }
        ticks += 1;
        if ticks.is_multiple_of(KEEP_ALIVE_EVERY) {
            player.write_all(&packet(sent::KEEP_ALIVE, &ticks.to_be_bytes())).await?;
        }
        idle(player, TICK).await?;
    }
}
