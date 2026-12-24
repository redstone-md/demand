//! Waiting in a world: the recorded island is sent as it is, and a boss bar on top tells how far the start is.

use std::io;
use std::time::Duration;

use tokio::io::{AsyncRead, AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

use super::rooms::Room;
use super::{Limbo, Outcome, Wait, part, text, words};
use crate::bridge::Context;
use crate::bridge::minecraft::packets::{self, Cursor, packet, string, write_varint};
use crate::bridge::minecraft::{Handshake, timed};
use crate::bridge::route::Peers;

/// How often the boss bar moves.
const TICK: Duration = Duration::from_secs(1);
/// In ticks. A client gives up after 30 seconds without one. Never right after the world: a client answers it at
/// once, and breaks off when it is still switching from its configuration.
const KEEP_ALIVE_EVERY: u64 = 10;
/// In ticks. The line above the hotbar fades after 3 seconds.
const HINT_EVERY: u64 = 2;
/// How long a player reads that the server is ready.
const FAREWELL: Duration = Duration::from_millis(1200);
/// A client loads its resources again on the way, which takes modded ones a while.
const CONFIGURE: Duration = Duration::from_secs(60);
/// The longest packet a client sends while it is configured: a mod's own message.
const MAX_SKIPPED: u64 = 1 << 20;
const MAX_NAME: usize = 16 * 4;
/// The one boss bar of the room.
const BAR: [u8; 16] = *b"demand-limbo-bar";
const GREEN: i32 = 3;

mod sent {
    pub const LOGIN_DONE: i32 = 2;
}

/// Packets of the client, whose ids are the same in every version with a room.
mod received {
    pub const LOGIN_ACKNOWLEDGED: i32 = 3;
    pub const CONFIGURATION_FINISHED: i32 = 3;
    pub const PACKS: i32 = 7;
}

pub async fn host(
    mut player: TcpStream,
    hello: Handshake,
    mut wait: Wait,
    limbo: &Limbo,
    context: &Context,
) -> io::Result<()> {
    let room = Room::load(hello.protocol, wait.route().island)?;
    enter(&mut player, &room).await?;
    greet(&mut player, &room, &wait).await?;
    match stay(&mut player, &room, &mut wait).await? {
        Outcome::Runs if wait.dial(context, None).await.is_ok() => {
            let (title, subtitle) = words::ready(wait.route().language);
            let bar = [&BAR[..], &[2], &1f32.to_be_bytes()].concat();
            player.write_all(&packet(room.ids.boss_bar, &bar)).await?;
            say(&mut player, &room, &title, &subtitle).await?;
            tokio::time::sleep(FAREWELL).await;
            limbo.note_sent(&Peers { player: player.peer_addr()?, bridge: player.local_addr()? });
            player.write_all(&packet(room.ids.transfer, &destination(&hello, &room)?)).await?;
        }
        _ => {
            let reason = text::nbt(&words::failed(wait.route().language));
            player.write_all(&packet(room.ids.disconnect, &reason)).await?;
        }
    }
    part(player).await
}

/// Answers the login; the player's client then waits to be configured.
pub async fn log_in(player: &mut TcpStream, room: &Room) -> io::Result<()> {
    let (id, start) = timed(packets::read_packet(player)).await?;
    let mut start = Cursor::new(&start);
    let name = start.prefixed()?;
    if id != 0 || name.len() > MAX_NAME {
        return Err(packets::invalid("expected the start of a login"));
    }
    let mut done = start.take(16)?.to_vec();
    write_varint(name.len() as i32, &mut done);
    done.extend_from_slice(name);
    done.extend_from_slice(&room.login_end);
    player.write_all(&packet(sent::LOGIN_DONE, &done)).await?;
    timed(until(player, received::LOGIN_ACKNOWLEDGED)).await.map(|_| ())
}

/// Takes the player from the login into the world.
async fn enter(player: &mut TcpStream, room: &Room) -> io::Result<()> {
    log_in(player, room).await?;
    tokio::time::timeout(CONFIGURE, async {
        player.write_all(&room.offer).await?;
        // The recorded configuration names the game's own data without its content, so the client must have it.
        if until(player, received::PACKS).await?.first().is_none_or(|count| *count == 0) {
            return Err(packets::invalid("the client lacks the data of its version"));
        }
        player.write_all(&room.configuration).await?;
        until(player, received::CONFIGURATION_FINISHED).await?;
        player.write_all(&room.world).await
    })
    .await?
}

/// Reads packets until the one with `wanted` and returns its data, cut to what matters here.
async fn until(player: &mut TcpStream, wanted: i32) -> io::Result<Vec<u8>> {
    loop {
        let length = u64::try_from(packets::read_varint(player).await?).unwrap_or(u64::MAX);
        if length == 0 || length > MAX_SKIPPED {
            return Err(packets::invalid("packet length out of range"));
        }
        let mut rest = (&mut *player).take(length);
        let id = packets::read_varint(&mut rest).await?;
        let mut start = Vec::new();
        (&mut rest).take(64).read_to_end(&mut start).await?;
        tokio::io::copy(&mut rest, &mut tokio::io::sink()).await?;
        if rest.limit() > 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        if id == wanted {
            return Ok(start);
        }
    }
}

/// The server's name as a title, and the boss bar.
async fn greet(player: &mut TcpStream, room: &Room, wait: &Wait) -> io::Result<()> {
    let route = wait.route();
    let (text, full) = words::bar(route.notice());
    let mut bar = BAR.to_vec();
    bar.push(0);
    bar.extend(text::nbt(&text));
    bar.extend(full.to_be_bytes());
    write_varint(GREEN, &mut bar);
    // No notches and no effects.
    bar.extend([0, 0]);
    player.write_all(&packet(room.ids.boss_bar, &bar)).await?;
    let title = serde_json::json!({ "text": route.title });
    say(player, room, &title, &words::hint(&route)).await
}

async fn say(
    player: &mut TcpStream,
    room: &Room,
    title: &serde_json::Value,
    subtitle: &serde_json::Value,
) -> io::Result<()> {
    // Fades in for 10 ticks, stays for 70, fades out for 20.
    let times: Vec<u8> = [10i32, 70, 20].into_iter().flat_map(i32::to_be_bytes).collect();
    player.write_all(&packet(room.ids.title_times, &times)).await?;
    player.write_all(&packet(room.ids.subtitle, &text::nbt(subtitle))).await?;
    player.write_all(&packet(room.ids.title, &text::nbt(title))).await
}

/// Keeps the player company until the wait is over. What the client sends is thrown away: nothing it does in
/// the room matters.
async fn stay(player: &mut TcpStream, room: &Room, wait: &mut Wait) -> io::Result<Outcome> {
    let (mut from, mut to) = player.split();
    let mut shown = None;
    let mut ticks = 0u64;
    loop {
        let outcome = wait.outcome();
        if outcome != Outcome::Waiting {
            return Ok(outcome);
        }
        let route = wait.route();
        let (text, full) = words::bar(route.notice());
        let mut news = packet(room.ids.boss_bar, &[&BAR[..], &[2], &full.to_be_bytes()].concat());
        if shown.as_ref() != Some(&text) {
            news.extend(packet(room.ids.boss_bar, &[&BAR[..], &[3], &text::nbt(&text)].concat()));
            shown = Some(text);
        }
        if ticks > 0 && ticks.is_multiple_of(KEEP_ALIVE_EVERY) {
            news.extend(packet(room.ids.keep_alive, &ticks.to_be_bytes()));
        }
        // The title says the same at first.
        if ticks >= 5 && ticks.is_multiple_of(HINT_EVERY) {
            news.extend(packet(room.ids.action_bar, &text::nbt(&words::hint(&route))));
        }
        to.write_all(&news).await?;
        ticks += 1;
        idle(&mut from, TICK).await?;
    }
}

/// Lets `time` pass and throws away what the client sends meanwhile; an error when it leaves.
pub async fn idle(from: &mut (impl AsyncRead + Unpin), time: Duration) -> io::Result<()> {
    let mut ignored = [0; 4096];
    let pause = tokio::time::sleep(time);
    tokio::pin!(pause);
    loop {
        tokio::select! {
            () = &mut pause => return Ok(()),
            read = from.read(&mut ignored) => if read? == 0 {
                return Err(io::ErrorKind::UnexpectedEof.into());
            },
        }
    }
}

/// The address the player joined by, which leads back here.
pub fn destination(hello: &Handshake, room: &Room) -> io::Result<Vec<u8>> {
    // Mod loaders add their mark after a zero byte; a name looked up through SRV can end with a dot.
    let host = hello.address.split('\0').next().unwrap_or_default().trim_end_matches('.');
    if host.is_empty() {
        return Err(packets::invalid("the client named no address"));
    }
    let mut destination = string(host);
    write_varint(hello.port.into(), &mut destination);
    destination.extend_from_slice(&room.transfer_end);
    Ok(destination)
}
