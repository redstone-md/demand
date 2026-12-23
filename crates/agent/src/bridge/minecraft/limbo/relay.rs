//! Playing through the bridge, and what happens when the game is suddenly gone: a player whose connection is
//! readable is told to connect again instead of losing it, and waits here until the server is back.
//!
//! With Mojang's check the game and the client encrypt everything between them, so nothing can be said in the
//! game's place. Those players are sent here by the server itself, which works only before a planned restart.

use std::io::{self, Read};
use std::time::Duration;

use demand_protocol::v1::BridgeState;
use flate2::read::ZlibDecoder;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::watch;

use super::rooms::Room;
use super::{Limbo, part, room};
use crate::bridge::minecraft::Handshake;
use crate::bridge::minecraft::packets::{self, Cursor, packet, write_varint};
use crate::bridge::route::{Io, Peers, Route};

/// How long the player stands still until control says whether the server comes back. A client gives up after
/// 30 seconds of silence.
const NEWS: Duration = Duration::from_secs(15);
/// The longest packet the game's own framing allows.
const MAX_FRAME: usize = (1 << 21) - 1;
/// A longer packet is never the one that says goodbye.
const MAX_GOODBYE: usize = 1 << 16;

/// Packets of the server whose ids are the same in every version with a room.
mod sent {
    pub const ENCRYPTION: i32 = 1;
    pub const LOGIN_DONE: i32 = 2;
    pub const COMPRESSION: i32 = 3;
    pub const CONFIGURATION_FINISHED: i32 = 3;
}

/// Relays the player until either side closes, and keeps them when the server went down without a word.
pub async fn relay(
    mut player: TcpStream,
    mut game: Box<dyn Io>,
    hello: &Handshake,
    mut routes: watch::Receiver<Route>,
    limbo: &Limbo,
) -> io::Result<()> {
    if !Room::exists(hello.protocol) {
        return tokio::io::copy_bidirectional(&mut player, &mut game).await.map(|_| ());
    }
    let peers = Peers { player: player.peer_addr()?, bridge: player.local_addr()? };
    let mut follow = Follow::default();
    if !gone(&mut player, &mut game, &mut follow).await? {
        return Ok(());
    }
    drop(game);
    let room = Room::load(hello.protocol, 0)?;
    if !follow.plays() || follow.last_id().is_none_or(|id| id == room.ids.disconnect) {
        return Ok(());
    }
    let back = async {
        let down = routes.wait_for(|route| {
            route.state == BridgeState::Starting || route.keeps_players && route.state != BridgeState::Running
        });
        tokio::time::timeout(NEWS, down).await.is_ok_and(|route| route.is_ok())
    };
    let left = async { tokio::io::copy(&mut player, &mut tokio::io::sink()).await };
    let back = tokio::select! {
        back = back => back,
        _ = left => false,
    };
    if back {
        limbo.note_sent(&peers);
        let destination = packet(room.ids.transfer, &room::destination(hello, &room)?);
        player.write_all(&follow.framed(destination)?).await?;
    }
    part(player).await
}

/// Passes everything on. True when the game closed the connection, false when the player did.
async fn gone(player: &mut TcpStream, game: &mut Box<dyn Io>, follow: &mut Follow) -> io::Result<bool> {
    let (mut from_player, mut to_player) = player.split();
    let (mut from_game, mut to_game) = tokio::io::split(game);
    let up = async {
        let copied = tokio::io::copy(&mut from_player, &mut to_game).await;
        let _ = to_game.shutdown().await;
        // A game that is gone shows on the other way, which also has its last words.
        if copied.is_err() {
            std::future::pending::<()>().await;
        }
    };
    let down = async {
        let mut bytes = vec![0; 16 * 1024];
        loop {
            let read = from_game.read(&mut bytes).await.unwrap_or(0);
            if read == 0 {
                return io::Result::Ok(());
            }
            let whole = follow.pass(&bytes[..read]);
            to_player.write_all(&whole).await?;
        }
    };
    tokio::pin!(down);
    tokio::select! {
        closed = &mut down => closed.map(|()| true),
        () = up => Ok(false),
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Phase {
    #[default]
    Login,
    Configuration,
    Play,
    /// Encrypted, or not what was expected: passed on unread.
    Blind,
}

/// What the game sends, read far enough to know where a packet ends and whether the player is in the world.
#[derive(Default)]
struct Follow {
    phase: Phase,
    compressed: bool,
    /// The start of a packet whose end has not come. A client could do nothing with it, and after half a packet
    /// nothing else could be said.
    held: Vec<u8>,
    last: Vec<u8>,
}

impl Follow {
    /// Takes what the game sent and returns what goes to the player now.
    fn pass(&mut self, bytes: &[u8]) -> Vec<u8> {
        self.held.extend_from_slice(bytes);
        let mut at = 0;
        let mut last = None;
        while self.phase != Phase::Blind {
            let mut start = Cursor::new(&self.held[at..]);
            let length = match start.varint() {
                Ok(length) => usize::try_from(length).ok().filter(|length| (1..=MAX_FRAME).contains(length)),
                Err(_) if self.held.len() - at < 5 => break,
                Err(_) => None,
            };
            let Some(length) = length else {
                self.phase = Phase::Blind;
                break;
            };
            let from = at + start.position();
            if self.held.len() < from + length {
                break;
            }
            at = from + length;
            if self.phase != Phase::Play {
                let body = self.held[from..at].to_vec();
                self.read(&body);
            }
            last = Some(from..at);
        }
        if self.phase == Phase::Blind {
            return std::mem::take(&mut self.held);
        }
        if let Some(last) = last {
            self.last.clear();
            if last.len() <= MAX_GOODBYE {
                self.last.extend_from_slice(&self.held[last]);
            }
        }
        self.held.drain(..at).collect()
    }

    /// Follows the login up to the world.
    fn read(&mut self, body: &[u8]) {
        self.phase = match (self.phase, self.id(body)) {
            (Phase::Login, Some(sent::ENCRYPTION)) => Phase::Blind,
            (Phase::Login, Some(sent::COMPRESSION)) => {
                self.compressed = true;
                Phase::Login
            }
            (Phase::Login, Some(sent::LOGIN_DONE)) => Phase::Configuration,
            (Phase::Configuration, Some(sent::CONFIGURATION_FINISHED)) => Phase::Play,
            (phase, Some(_)) => phase,
            (_, None) => Phase::Blind,
        };
    }

    fn plays(&self) -> bool {
        self.phase == Phase::Play
    }

    /// The id of the last whole packet.
    fn last_id(&self) -> Option<i32> {
        self.id(&self.last)
    }

    fn id(&self, body: &[u8]) -> Option<i32> {
        let mut body = Cursor::new(body);
        if self.compressed && body.varint().ok()? > 0 {
            let mut start = Vec::new();
            ZlibDecoder::new(body.rest()).take(5).read_to_end(&mut start).ok()?;
            return Cursor::new(&start).varint().ok();
        }
        body.varint().ok()
    }

    /// A framed packet as this connection wants it: with compression on, one that is not says so.
    fn framed(&self, whole: Vec<u8>) -> io::Result<Vec<u8>> {
        if !self.compressed {
            return Ok(whole);
        }
        let mut body = Cursor::new(&whole);
        let length = body.varint()?.checked_add(1).ok_or_else(|| packets::invalid("packet too long"))?;
        let mut framed = Vec::with_capacity(whole.len() + 2);
        write_varint(length, &mut framed);
        framed.push(0);
        framed.extend_from_slice(body.rest());
        Ok(framed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whole_packets_pass_and_half_a_packet_waits_for_its_end() {
        let mut follow = Follow::default();
        // The login is done, the configuration too, and the first packet of the world is cut in the middle.
        let mut stream = [packet(3, &[1]), vec![2, 0, 2], vec![2, 0, 3], vec![5, 0, 9, 1, 2, 3]].concat();
        let end = stream.split_off(stream.len() - 2);
        let seen = follow.pass(&stream);
        assert_eq!(seen.len(), 3 + 3 + 3);
        assert!(follow.plays());
        assert_eq!(follow.pass(&end), [5, 0, 9, 1, 2, 3]);
        assert_eq!(follow.last_id(), Some(9));
    }

    #[test]
    fn an_encrypted_connection_is_passed_on_unread() {
        let mut follow = Follow::default();
        let request = packet(1, &[0; 40]);
        assert_eq!(follow.pass(&request), request);
        assert_eq!(follow.pass(&[0xff; 7]), [0xff; 7]);
        assert!(!follow.plays());
    }
}
