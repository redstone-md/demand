//! Valve's server queries over UDP, through the `a2s` crate: A2S_INFO for the count and A2S_PLAYER for the
//! names, with the challenge either may ask for.

use std::net::SocketAddr;
use std::time::Duration;

use a2s::A2SClient;
use a2s::info::{Info, ServerType};
use anyhow::{Context, Result, ensure};
use demand_protocol::v1::PlayerCount;

const TIMEOUT: Duration = Duration::from_secs(3);

pub async fn query(address: SocketAddr) -> Result<PlayerCount> {
    let mut client = A2SClient::new().await.context("cannot open a socket")?;
    client.set_timeout(TIMEOUT)?;
    let info = client.info(address).await.context("no answer to A2S_INFO")?;
    // SourceTV answers on its own port with its spectators, so an empty relay would hide a full game.
    ensure!(!matches!(info.server_type, ServerType::SourceTV), "this is a SourceTV relay, not the game");
    let online = online(&info);
    // Many games switch A2S_PLAYER off or answer with blank names; the count stands without them.
    let names = if online > 0 && info.bots == 0 {
        client.players(address).await.unwrap_or_default().into_iter().map(|player| player.name).collect()
    } else {
        Vec::new()
    };
    let max = keyword(&info, "mp").unwrap_or(0).max(info.max_players.into());
    Ok(PlayerCount {
        server_id: String::new(),
        online,
        max: (max > 0).then_some(max),
        names: names.into_iter().filter(|name: &String| !name.trim().is_empty()).collect(),
    })
}

/// People on the server. Steam counts bots as players. The count is one byte, so Rust also reports it as the
/// keyword `cp256`; the larger wins, since a wrapped byte would show a full server as empty.
fn online(info: &Info) -> u32 {
    let people = info.players.checked_sub(info.bots).unwrap_or(info.players);
    keyword(info, "cp").unwrap_or(0).max(people.into())
}

/// The number after `prefix` in the server's comma-separated keywords.
fn keyword(info: &Info, prefix: &str) -> Option<u32> {
    let keywords = info.extended_server_info.keywords.as_deref()?;
    keywords.split(',').find_map(|word| word.trim().strip_prefix(prefix)?.parse().ok())
}

#[cfg(test)]
mod tests {
    use tokio::net::UdpSocket;

    use super::*;

    const CHALLENGE: [u8; 4] = [0x0a, 0x08, 0x5e, 0xea];

    fn info(players: u8, bots: u8, kind: u8, keywords: &str) -> Vec<u8> {
        let mut packet = b"\xff\xff\xff\xffI\x11Name\0map\0rust\0Rust\0\0\0".to_vec();
        packet.extend([players, 50, bots, kind, b'l', 0, 1]);
        packet.extend(b"1.0\0\x20");
        packet.extend(keywords.as_bytes());
        packet.push(0);
        packet
    }

    fn players(names: &[&str]) -> Vec<u8> {
        let mut packet = b"\xff\xff\xff\xffD".to_vec();
        packet.push(u8::try_from(names.len()).unwrap());
        for name in names {
            packet.push(0);
            packet.extend(name.as_bytes());
            packet.extend([0; 9]);
        }
        packet
    }

    /// A game server that wants its challenge echoed before it answers; `None` never answers A2S_PLAYER.
    async fn game(info: Vec<u8>, players: Option<Vec<u8>>) -> SocketAddr {
        let socket = UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let address = socket.local_addr().unwrap();
        tokio::spawn(async move {
            let mut request = [0u8; 64];
            loop {
                let (read, from) = socket.recv_from(&mut request).await.unwrap();
                let known = request[..read].ends_with(&CHALLENGE);
                let answer = match request[4] {
                    _ if !known => [b"\xff\xff\xff\xffA".as_slice(), &CHALLENGE].concat(),
                    b'T' => info.clone(),
                    _ => match &players {
                        Some(players) => players.clone(),
                        None => continue,
                    },
                };
                socket.send_to(&answer, from).await.unwrap();
            }
        });
        address
    }

    #[tokio::test]
    async fn counts_people_and_names_them_through_the_challenge() {
        let address = game(info(2, 0, b'd', "mp50"), Some(players(&["Alex", ""]))).await;
        let count = query(address).await.unwrap();
        assert_eq!((count.online, count.max), (2, Some(50)));
        assert_eq!(count.names, vec!["Alex".to_owned()]);
    }

    #[tokio::test]
    async fn a_count_past_one_byte_is_read_from_the_keywords() {
        // 256 players wrap to 0 in the count byte.
        let address = game(info(0, 0, b'd', "mp300,cp256,qp0"), None).await;
        let count = query(address).await.unwrap();
        assert_eq!((count.online, count.max), (256, Some(300)));
        assert!(count.names.is_empty());
    }

    #[tokio::test]
    async fn bots_are_not_people_and_a_tv_relay_is_not_the_game() {
        let bots = game(info(5, 4, b'd', ""), None).await;
        assert_eq!(query(bots).await.unwrap().online, 1);
        let relay = game(info(0, 0, b'p', ""), None).await;
        assert!(query(relay).await.is_err());
    }

    #[tokio::test]
    async fn a_silent_port_is_an_error_and_never_an_empty_server() {
        let silent = UdpSocket::bind("127.0.0.1:0").await.unwrap();
        assert!(query(silent.local_addr().unwrap()).await.is_err());
    }
}
