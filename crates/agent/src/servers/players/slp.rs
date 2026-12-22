//! Minecraft Java's Server List Ping, through `craftping`: the same status request the multiplayer
//! screen sends, answered with the online count, the limit and a sample of names.

use std::net::SocketAddr;
use std::time::Duration;

use anyhow::{Context, Result};
use demand_agent::bridge::proxy;
use demand_protocol::v1::PlayerCount;
use tokio::io::{AsyncRead, AsyncWrite, AsyncWriteExt};
use tokio::net::TcpStream;

/// A busy server answers in milliseconds; a hung one must not hold the poller.
const TIMEOUT: Duration = Duration::from_secs(5);
/// Servers that hide their players fill the sample with this id.
const ANONYMOUS: &str = "00000000-0000-0000-0000-000000000000";

/// Asks the server at `game`. With `proxied`, the game reads a PROXY header first: Paper and
/// Velocity drop connections without one once the protocol is on, so the ping opens with a LOCAL header.
pub async fn query(game: SocketAddr, proxied: bool) -> Result<PlayerCount> {
    tokio::time::timeout(TIMEOUT, async {
        let mut stream = TcpStream::connect(game).await.context("cannot connect")?;
        if proxied {
            stream.write_all(&proxy::local()).await.context("cannot send the PROXY header")?;
        }
        ping(&mut stream, game.port()).await
    })
    .await
    .context("no answer in time")?
}

/// Sends the status request over `stream` and reads the answer.
pub async fn ping<S: AsyncRead + AsyncWrite + Unpin>(stream: &mut S, port: u16) -> Result<PlayerCount> {
    let response = craftping::tokio::ping(stream, "localhost", port, craftping::PROTOCOL_VERSION_NOT_SET)
        .await
        .context("the server did not answer the status request")?;
    let names = response
        .sample
        .unwrap_or_default()
        .into_iter()
        .filter(|player| player.id != ANONYMOUS)
        .map(|player| player.name)
        .collect();
    Ok(PlayerCount {
        server_id: String::new(),
        online: u32::try_from(response.online_players).unwrap_or(u32::MAX),
        max: u32::try_from(response.max_players).ok(),
        names,
    })
}

#[cfg(test)]
mod tests {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    use super::*;

    fn varint(mut value: usize, out: &mut Vec<u8>) {
        while value >= 0x80 {
            out.push(u8::try_from(value & 0x7f).unwrap() | 0x80);
            value >>= 7;
        }
        out.push(u8::try_from(value).unwrap());
    }

    /// A status packet: its length, id 0, then the JSON as a length-prefixed string.
    fn packet(json: &str) -> Vec<u8> {
        let mut body = vec![0x00];
        varint(json.len(), &mut body);
        body.extend_from_slice(json.as_bytes());
        let mut framed = Vec::new();
        varint(body.len(), &mut framed);
        framed.extend(body);
        framed
    }

    #[tokio::test]
    async fn reads_the_count_limit_and_named_players() {
        let json = r#"{"version":{"name":"1.21","protocol":767},"players":{"max":20,"online":3,
            "sample":[{"name":"Alex","id":"5e3b0f5c-0000-0000-0000-000000000001"},
                      {"name":"Anonymous Player","id":"00000000-0000-0000-0000-000000000000"}]},
            "description":"hi"}"#;
        let (mut client, mut server) = tokio::io::duplex(1024);
        let answer = tokio::spawn(async move {
            let mut request = [0u8; 64];
            let read = server.read(&mut request).await.unwrap();
            // Handshake: packet id 0, then the status request, which ends with `1, 0` (length 1, id 0).
            assert_eq!(request[1], 0x00);
            assert_eq!(&request[read - 2..read], &[0x01, 0x00]);
            server.write_all(&packet(json)).await.unwrap();
        });
        let count = ping(&mut client, 25565).await.unwrap();
        answer.await.unwrap();
        assert_eq!((count.online, count.max), (3, Some(20)));
        assert_eq!(count.names, vec!["Alex".to_owned()]);
    }
}
