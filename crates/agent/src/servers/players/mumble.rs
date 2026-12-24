//! Mumble's server list ping over UDP: 12 bytes out, 24 back with the users who signed in, bots left out.

use std::net::SocketAddr;
use std::time::Duration;

use anyhow::{Context, Result, ensure};
use demand_protocol::v1::PlayerCount;
use tokio::net::UdpSocket;

const TIMEOUT: Duration = Duration::from_secs(3);
/// Version, echoed identifier, users, user limit and bandwidth.
const ANSWER: usize = 4 + 8 + 4 + 4 + 4;

pub async fn query(address: SocketAddr) -> Result<PlayerCount> {
    let socket = UdpSocket::bind("0.0.0.0:0").await.context("cannot open a socket")?;
    socket.connect(address).await?;
    let ident: [u8; 8] = rand::random();
    socket.send(&[&[0; 4], &ident[..]].concat()).await.context("cannot send the ping")?;
    let mut answer = [0u8; ANSWER + 1];
    let read = tokio::time::timeout(TIMEOUT, socket.recv(&mut answer))
        .await
        .context("no answer in time; `allowping` may be off in murmur.ini")??;
    ensure!(read == ANSWER && answer[4..12] == ident, "the answer is not for this ping");
    let number = |at: usize| u32::from_be_bytes([answer[at], answer[at + 1], answer[at + 2], answer[at + 3]]);
    Ok(PlayerCount { online: number(12), max: Some(number(16)), ..PlayerCount::default() })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Answers as Mumble 1.5.915 did, with `ident` in place of the one it was asked with.
    async fn server(ident: Option<[u8; 8]>) -> SocketAddr {
        let socket = UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let address = socket.local_addr().unwrap();
        tokio::spawn(async move {
            let mut ping = [0u8; 64];
            let (read, from) = socket.recv_from(&mut ping).await.unwrap();
            assert_eq!((read, &ping[..4]), (12, &[0u8; 4][..]));
            let echoed = ident.unwrap_or_else(|| ping[4..12].try_into().unwrap());
            let answer = [&[0, 1, 5, 0xff], &echoed[..], &[0, 0, 0, 1], &[0, 0, 0, 100], &[0, 8, 0x83, 0xb0]].concat();
            socket.send_to(&answer, from).await.unwrap();
        });
        address
    }

    #[tokio::test]
    async fn counts_users_and_ignores_the_answer_to_another_ping() {
        let count = query(server(None).await).await.unwrap();
        assert_eq!((count.online, count.max), (1, Some(100)));
        assert!(query(server(Some([7; 8])).await).await.is_err());
    }
}
