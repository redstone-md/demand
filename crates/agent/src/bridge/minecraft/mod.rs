//! What a bridge tells Minecraft Java clients while the server is not running: the multiplayer screen
//! gets a status with a "sleeping" MOTD, and a join is turned away with a message after it started the
//! server.

mod packets;
mod versions;

use std::io;
use std::time::Duration;

use tokio::io::{AsyncRead, AsyncWrite, AsyncWriteExt};

pub use packets::{Handshake, Intent, read_handshake};
pub use versions::{Version, Versions};

/// A client that stops talking mid-handshake is dropped after this long.
const READ_TIMEOUT: Duration = Duration::from_secs(5);
/// The version name shown before the bridge has seen the real server answer.
const UNKNOWN_VERSION: &str = "Demand";

/// What the bridge says, by server state, with the minutes a start takes; 0 or 1 reads as about a minute.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Notice {
    Sleeping(u32),
    Starting(u32),
}

impl Notice {
    /// The MOTD on the multiplayer screen.
    pub fn motd(self) -> String {
        match self {
            Self::Sleeping(_) => "Sleeping \u{2014} join to start".into(),
            Self::Starting(minutes) if minutes > 1 => format!("Starting \u{2014} rejoin in about {minutes} min"),
            Self::Starting(_) => "Starting \u{2014} rejoin in about a minute".into(),
        }
    }

    /// Why a join was turned away.
    pub fn disconnect(self) -> String {
        match self {
            Self::Sleeping(minutes) | Self::Starting(minutes) if minutes > 1 => {
                format!("Starting, rejoin in ~{minutes} min")
            }
            _ => "Starting, rejoin in ~1 min".into(),
        }
    }
}

/// The status JSON. Without a known version the client's own protocol is echoed, so the server does not
/// show as incompatible on the multiplayer screen.
pub fn status_json(notice: Notice, version: Option<&Version>, client_protocol: i32) -> String {
    let (name, protocol) = match version {
        Some(version) => (version.name.as_str(), version.protocol),
        None => (UNKNOWN_VERSION, client_protocol),
    };
    serde_json::json!({
        "version": { "name": name, "protocol": protocol },
        "players": { "max": 0, "online": 0 },
        "description": { "text": notice.motd() },
    })
    .to_string()
}

/// Answers one connection whose handshake was already read: the status exchange, or a login disconnect.
pub async fn answer<S>(
    stream: &mut S,
    handshake: Handshake,
    notice: Notice,
    version: Option<&Version>,
) -> io::Result<()>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    match handshake.intent {
        Intent::Status => {
            let (id, _) = timed(packets::read_packet(stream)).await?;
            if id != 0 {
                return Ok(());
            }
            let json = status_json(notice, version, handshake.protocol);
            stream.write_all(&packets::packet(0, &packets::string(&json))).await?;
            // The client measures latency with a ping carrying a number it wants back.
            if let Ok((1, payload)) = timed(packets::read_packet(stream)).await {
                stream.write_all(&packets::packet(1, &payload)).await?;
            }
        }
        Intent::Login => {
            let reason = serde_json::json!({ "text": notice.disconnect() }).to_string();
            stream.write_all(&packets::packet(0, &packets::string(&reason))).await?;
        }
    }
    stream.flush().await?;
    stream.shutdown().await
}

/// Reads the handshake within the read timeout.
pub async fn handshake<S: AsyncRead + Unpin>(stream: &mut S) -> io::Result<Handshake> {
    timed(read_handshake(stream)).await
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

    async fn exchange(client_sends: Vec<u8>, version: Option<Version>) -> Vec<u8> {
        let (mut client, mut server) = tokio::io::duplex(4096);
        client.write_all(&client_sends).await.unwrap();
        let handshake = handshake(&mut server).await.unwrap();
        answer(&mut server, handshake, Notice::Sleeping(0), version.as_ref()).await.unwrap();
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
        let version = Version { name: "Paper 1.21.1".into(), protocol: 767 };
        let received = exchange(sent, Some(version.clone())).await;

        let json = status_json(Notice::Sleeping(0), Some(&version), 767);
        let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed["version"]["name"], "Paper 1.21.1");
        assert_eq!(parsed["description"]["text"], "Sleeping \u{2014} join to start");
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
    async fn a_join_is_turned_away_with_the_starting_message() {
        let received = exchange(hello(2), None).await;
        let reason = r#"{"text":"Starting, rejoin in ~1 min"}"#;
        let mut expected = vec![(reason.len() + 2) as u8, 0x00, reason.len() as u8];
        expected.extend_from_slice(reason.as_bytes());
        assert_eq!(received, expected);
    }

    #[test]
    fn an_unknown_version_echoes_the_clients_protocol() {
        let json: serde_json::Value = serde_json::from_str(&status_json(Notice::Starting(0), None, 770)).unwrap();
        assert_eq!(json["version"]["protocol"], 770);
        assert_eq!(json["description"]["text"], "Starting \u{2014} rejoin in about a minute");
        assert_eq!(Notice::Starting(4).motd(), "Starting \u{2014} rejoin in about 4 min");
        assert_eq!(Notice::Sleeping(4).disconnect(), "Starting, rejoin in ~4 min");
    }
}
