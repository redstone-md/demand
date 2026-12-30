//! What a bridge tells Minecraft Java clients while the server is not running: the multiplayer screen
//! gets the server's own icon and first MOTD line with its state below. A join starts the server; the player
//! waits for it in [`limbo`], or is turned away with a message.

mod learned;
pub mod limbo;
mod motd;
mod notice;
mod packets;

use std::io;
use std::time::Duration;

use serde_json::{Value, json};
use tokio::io::{AsyncRead, AsyncWrite, AsyncWriteExt};

pub use learned::{Learned, LearnedStatuses};
pub use notice::{Language, Moment, Notice};
pub use packets::{Handshake, Intent, read_handshake};

/// A client that stops talking mid-handshake is dropped after this long.
const READ_TIMEOUT: Duration = Duration::from_secs(5);
/// How soon a packet that came in parts is looked at again.
const PEEK_AGAIN: Duration = Duration::from_millis(20);
/// The version name shown before the bridge has seen the real server answer.
const UNKNOWN_VERSION: &str = "Demand";
/// The longest status a client reads, in UTF-16 units; the icon goes first when it would be longer.
const MAX_STATUS: usize = 32_767;

/// What the bridge knows of a server that does not run.
#[derive(Clone, Debug)]
pub struct Absent {
    /// The server's name in the panel, the first line until its own MOTD was seen; may be empty.
    pub name: String,
    pub learned: Option<Learned>,
    pub notice: Notice,
}

impl Absent {
    /// The status JSON. Without a known version the client's own protocol is echoed, so the server does not
    /// show as incompatible on the multiplayer screen.
    pub fn status_json(&self, client_protocol: i32) -> String {
        let learned = self.learned.as_ref();
        let own_line = learned.and_then(|learned| learned.motd.clone());
        let first = own_line.or_else(|| (!self.name.is_empty()).then(|| json!({ "text": self.name })));
        let mut lines: Vec<Value> = first.into_iter().chain([json!({ "text": "\n" })]).collect();
        if lines.len() == 1 {
            lines.clear();
        }
        lines.extend(self.notice.line());
        let mut status = json!({
            "version": {
                "name": learned.map_or(UNKNOWN_VERSION, |learned| learned.version.as_str()),
                "protocol": learned.map_or(client_protocol, |learned| learned.protocol),
            },
            "players": { "max": learned.map_or(0, |learned| learned.max_players), "online": 0 },
            "description": { "text": "", "extra": lines },
        });
        let plain = status.to_string();
        if let Some(icon) = learned.and_then(|learned| learned.favicon.as_deref())
            && plain.len() + icon.len() + "\"favicon\":\"\",".len() <= MAX_STATUS
        {
            status["favicon"] = icon.into();
            return status.to_string();
        }
        plain
    }

    /// Why a join was turned away, as the login disconnect carries it.
    fn reason_json(&self) -> String {
        json!({ "text": "", "extra": self.notice.disconnect() }).to_string()
    }
}

/// Answers one connection whose handshake was already read: the status exchange, or a login disconnect.
pub async fn answer<S>(stream: &mut S, handshake: &Handshake, absent: &Absent) -> io::Result<()>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    match handshake.intent {
        Intent::Status => {
            let (id, _) = timed(packets::read_packet(stream)).await?;
            if id != 0 {
                return Ok(());
            }
            let json = absent.status_json(handshake.protocol);
            stream.write_all(&packets::packet(0, &packets::string(&json))).await?;
            // The client measures latency with a ping carrying a number it wants back.
            if let Ok((1, payload)) = timed(packets::read_packet(stream)).await {
                stream.write_all(&packets::packet(1, &payload)).await?;
            }
        }
        Intent::Login => {
            stream.write_all(&packets::packet(0, &packets::string(&absent.reason_json()))).await?;
        }
    }
    stream.flush().await?;
    stream.shutdown().await?;
    // Closed with the login unread, the connection would be reset, and the client might lose the message.
    let _ = timed(tokio::io::copy(stream, &mut tokio::io::sink())).await;
    Ok(())
}

/// Reads the handshake within the read timeout.
pub async fn handshake<S: AsyncRead + Unpin>(stream: &mut S) -> io::Result<Handshake> {
    timed(read_handshake(stream)).await
}

/// Whether a client from before 1.7 pings, whose packets have no length. Nothing is taken from the stream.
pub async fn is_ancient(stream: &tokio::net::TcpStream) -> bool {
    let mut first = [0];
    timed(stream.peek(&mut first)).await.is_ok() && first == [0xfe]
}

/// The name of a player whose handshake was read and who now logs in. Nothing is taken from the stream, so
/// whoever keeps or relays the player reads the packet itself. Nobody has checked yet that the name is theirs.
pub async fn peek_name(stream: &tokio::net::TcpStream) -> io::Result<String> {
    timed(async {
        let mut start = [0; packets::NAME_WITHIN];
        loop {
            let read = stream.peek(&mut start).await?;
            match packets::login_name(&start[..read]) {
                Ok(name) => return Ok(name),
                Err(error) if read == 0 || read == start.len() => return Err(error),
                // The rest of the packet is on its way; a peek does not wait for it.
                Err(_) => tokio::time::sleep(PEEK_AGAIN).await,
            }
        }
    })
    .await
}

async fn timed<T>(future: impl Future<Output = io::Result<T>>) -> io::Result<T> {
    tokio::time::timeout(READ_TIMEOUT, future).await.map_err(|_| io::Error::from(io::ErrorKind::TimedOut))?
}

#[cfg(test)]
mod tests {
    use tokio::io::AsyncReadExt;

    use super::*;

    /// Handshake for protocol 767, address "a", port 25565, then `next` (1 status, 2 login).
    fn hello(next: u8) -> Vec<u8> {
        let mut data = Vec::new();
        packets::write_varint(767, &mut data);
        data.extend(packets::string("a"));
        data.extend(25565u16.to_be_bytes());
        data.push(next);
        packets::packet(0, &data)
    }

    fn asleep(learned: Option<Learned>, moment: Moment) -> Absent {
        Absent { name: "Ocean".into(), learned, notice: Notice { language: Language::En, moment } }
    }

    fn ocean() -> Learned {
        Learned {
            version: "NeoForge 1.21.1".into(),
            protocol: 767,
            max_players: 12,
            motd: Some(json!({ "text": "OceanBlock", "color": "aqua" })),
            favicon: Some("data:image/png;base64,iVBORw0KGgo=".into()),
        }
    }

    async fn exchange(client_sends: Vec<u8>, absent: &Absent) -> Vec<u8> {
        let (mut client, mut server) = tokio::io::duplex(4096);
        client.write_all(&client_sends).await.unwrap();
        let handshake = handshake(&mut server).await.unwrap();
        answer(&mut server, &handshake, absent).await.unwrap();
        drop(server);
        let mut received = Vec::new();
        client.read_to_end(&mut received).await.unwrap();
        received
    }

    #[tokio::test]
    async fn a_sleeping_server_answers_the_list_ping_and_the_latency_ping() {
        let mut sent = hello(1);
        sent.extend(packets::packet(0, &[]));
        sent.extend(packets::packet(1, &42i64.to_be_bytes()));
        let absent = asleep(Some(ocean()), Moment::Sleeping { expected: 0 });
        let received = exchange(sent, &absent).await;

        let json = absent.status_json(767);
        // Length, id 0 and the JSON as a VarInt-prefixed string; then the pong: length 9, id 1, the same 42.
        let mut body = vec![0x00];
        packets::write_varint(json.len() as i32, &mut body);
        body.extend_from_slice(json.as_bytes());
        let mut expected = Vec::new();
        packets::write_varint(body.len() as i32, &mut expected);
        expected.extend(body);
        expected.extend([0x09, 0x01, 0, 0, 0, 0, 0, 0, 0, 42]);
        assert_eq!(received, expected);
    }

    #[tokio::test]
    async fn a_join_is_turned_away_with_the_time_left() {
        let received = exchange(hello(2), &asleep(None, Moment::Starting { elapsed: 30, expected: 90 })).await;
        // Two length bytes, id 0, two bytes of string length, then the reason.
        let reason: Value = serde_json::from_slice(&received[5..]).unwrap();
        let expected = json!({ "text": "", "extra": [
            { "text": "Starting: about 60 s left.", "color": "yellow" },
            { "text": "\n\nJoin again in a minute.", "color": "gray" },
        ] });
        assert_eq!(reason, expected);
    }

    #[test]
    fn every_state_keeps_the_servers_own_look_above_its_state() {
        let status =
            |moment| -> Value { serde_json::from_str(&asleep(Some(ocean()), moment).status_json(770)).unwrap() };
        let expected = |second: Value| {
            let mut extra = vec![json!({ "text": "OceanBlock", "color": "aqua" }), json!({ "text": "\n" })];
            extra.extend(second.as_array().unwrap().clone());
            json!({
                "version": { "name": "NeoForge 1.21.1", "protocol": 767 },
                "players": { "max": 12, "online": 0 },
                "description": { "text": "", "extra": extra },
                "favicon": "data:image/png;base64,iVBORw0KGgo=",
            })
        };
        assert_eq!(
            status(Moment::Sleeping { expected: 0 }),
            expected(json!([
                { "text": "Sleeping", "color": "gray" }, { "text": " \u{2014} join to start", "color": "green" },
            ]))
        );
        assert_eq!(
            status(Moment::Starting { elapsed: 45, expected: 90 }),
            expected(json!([
                { "text": "Starting ", "color": "yellow" }, { "text": "||||||||||", "color": "green" },
                { "text": "||||||||||", "color": "dark_gray" }, { "text": " 45 of ~90 s", "color": "gray" },
            ]))
        );
        assert_eq!(
            status(Moment::Saving { queued: true }),
            expected(json!([
                { "text": "Saving the world", "color": "gold" },
                { "text": " \u{2014} starts right after", "color": "gray" },
            ]))
        );
    }

    #[test]
    fn a_server_never_seen_shows_its_panel_name_and_the_clients_protocol() {
        let json: Value =
            serde_json::from_str(&asleep(None, Moment::Sleeping { expected: 0 }).status_json(770)).unwrap();
        assert_eq!(json["version"], json!({ "name": "Demand", "protocol": 770 }));
        assert_eq!(json["description"]["extra"][0]["text"], "Ocean");
        assert_eq!(json.get("favicon"), None);
    }

    #[test]
    fn an_icon_that_would_make_the_status_unreadable_is_left_out() {
        let icon = format!("data:image/png;base64,iVBORw0KGgo{}", "A".repeat(MAX_STATUS));
        let learned = Learned { favicon: Some(icon), ..ocean() };
        assert!(asleep(Some(learned), Moment::Sleeping { expected: 0 }).status_json(767).len() < 1000);
    }
}
