//! Minecraft Bedrock's RakNet unconnected ping: what the client's server list sends, answered with one line
//! of `;`-separated fields. The protocol has no player names.

use std::net::SocketAddr;
use std::time::Duration;

use anyhow::{Context, Result, ensure};
use demand_protocol::v1::PlayerCount;
use tokio::net::UdpSocket;

const TIMEOUT: Duration = Duration::from_secs(3);
const PING: u8 = 0x01;
const PONG: u8 = 0x1c;
/// RakNet's marker of packets outside a connection.
const MAGIC: [u8; 16] =
    [0x00, 0xff, 0xff, 0x00, 0xfe, 0xfe, 0xfe, 0xfe, 0xfd, 0xfd, 0xfd, 0xfd, 0x12, 0x34, 0x56, 0x78];
/// The pong before its text: id, echoed time, server id, magic and the text's length.
const PONG_HEADER: usize = 1 + 8 + 8 + 16 + 2;

pub async fn query(address: SocketAddr) -> Result<PlayerCount> {
    let socket = UdpSocket::bind("0.0.0.0:0").await.context("cannot open a socket")?;
    socket.connect(address).await?;
    let time: [u8; 8] = rand::random();
    let client: [u8; 8] = rand::random();
    socket.send(&[&[PING], &time[..], &MAGIC, &client].concat()).await.context("cannot send the ping")?;
    let mut answer = [0u8; 2048];
    let read = tokio::time::timeout(TIMEOUT, socket.recv(&mut answer)).await.context("no answer in time")??;
    let text = pong(&answer[..read], time)?;
    count(&text)
}

/// The pong's text, when the packet answers the ping sent at `time`.
fn pong(packet: &[u8], time: [u8; 8]) -> Result<String> {
    ensure!(packet.len() >= PONG_HEADER && packet[0] == PONG, "the answer is not a pong");
    ensure!(packet[1..9] == time && packet[17..33] == MAGIC, "the pong answers another ping");
    let length = usize::from(u16::from_be_bytes([packet[33], packet[34]]));
    let text = packet[PONG_HEADER..].get(..length).context("the pong is cut short")?;
    Ok(String::from_utf8_lossy(text).into_owned())
}

/// Reads `MCPE;name;protocol;version;online;max;…`. A name with a bare `;` shifts the fields, so the protocol
/// and both numbers must be where they belong.
fn count(text: &str) -> Result<PlayerCount> {
    let text = text.replace("\\;", " ");
    let fields: Vec<&str> = text.split(';').collect();
    let number = |at: usize| fields.get(at).and_then(|field| field.trim().parse::<u32>().ok());
    ensure!(matches!(fields[0], "MCPE" | "MCEE") && number(2).is_some(), "unexpected pong {text:?}");
    ensure!(fields.get(3).is_some_and(|version| version.contains('.')), "unexpected pong {text:?}");
    let online = number(4).with_context(|| format!("no player count in {text:?}"))?;
    let max = number(5).with_context(|| format!("no player limit in {text:?}"))?;
    Ok(PlayerCount { server_id: String::new(), online, max: Some(max), names: Vec::new() })
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn game(text: &'static str) -> SocketAddr {
        let socket = UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let address = socket.local_addr().unwrap();
        tokio::spawn(async move {
            let mut ping = [0u8; 64];
            let (read, from) = socket.recv_from(&mut ping).await.unwrap();
            assert_eq!((read, ping[0]), (33, PING));
            assert_eq!(ping[9..25], MAGIC);
            let length = u16::try_from(text.len()).unwrap().to_be_bytes();
            let pong = [&[PONG], &ping[1..9], &[7; 8], &MAGIC, &length, text.as_bytes()].concat();
            socket.send_to(&pong, from).await.unwrap();
        });
        address
    }

    #[tokio::test]
    async fn reads_the_count_of_a_server_with_an_escaped_name() {
        let address = game("MCPE;Friends\\;co;827;1.21.100;3;10;1234567890;world;Survival;1;19132;19133;").await;
        let count = query(address).await.unwrap();
        assert_eq!((count.online, count.max), (3, Some(10)));
        assert!(count.names.is_empty());
    }

    #[tokio::test]
    async fn a_pong_with_shifted_fields_is_no_count() {
        let address = game("MCPE;a;0;0;827;1.21.100;3;10;1234567890;world;").await;
        assert!(query(address).await.is_err());
    }
}
