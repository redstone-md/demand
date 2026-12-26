//! The `getinfo` request of Quake 3's descendants: what their server browsers send, answered with one line of
//! `\key\value` pairs. It tells how many of the clients are bots, but no names.

use std::collections::HashMap;
use std::net::SocketAddr;
use std::time::Duration;

use anyhow::{Context, Result, ensure};
use demand_protocol::v1::PlayerCount;
use tokio::net::UdpSocket;

const TIMEOUT: Duration = Duration::from_secs(3);
const HEADER: &[u8] = b"\xff\xff\xff\xff";
const ANSWER: &str = "infoResponse";
/// Names engines give the number of people without bots: ioquake3 and ET: Legacy.
const HUMANS: [&str; 2] = ["g_humanplayers", "humans"];

pub async fn query(address: SocketAddr) -> Result<PlayerCount> {
    let socket = UdpSocket::bind("0.0.0.0:0").await.context("cannot open a socket")?;
    socket.connect(address).await?;
    let challenge = format!("{:08x}", rand::random::<u32>());
    let ask = [HEADER, b"getinfo ", challenge.as_bytes()].concat();
    socket.send(&ask).await.context("cannot send the query")?;
    let mut answer = [0u8; 4096];
    let read = tokio::time::timeout(TIMEOUT, socket.recv(&mut answer)).await.context("no answer in time")??;
    count(&answer[..read], &challenge)
}

/// Without a number of people or bots every client counts, so a server with bots never looks empty by mistake.
fn count(packet: &[u8], challenge: &str) -> Result<PlayerCount> {
    let text = String::from_utf8_lossy(packet.strip_prefix(HEADER).context("the answer has no header")?).into_owned();
    let pairs = text.strip_prefix(ANSWER).context("the answer is of another kind")?.trim();
    let parts: Vec<&str> = pairs.strip_prefix('\\').context("the answer has no values")?.split('\\').collect();
    let values: HashMap<&str, &str> = parts.as_chunks::<2>().0.iter().map(|[key, value]| (*key, *value)).collect();
    ensure!(values.get("challenge") == Some(&challenge), "the answer is to another query");
    let number = |key: &str| values.get(key).and_then(|value| value.trim().parse::<u32>().ok());
    let clients = || Some(number("clients")?.saturating_sub(number("bots").unwrap_or(0)));
    let online = HUMANS.into_iter().find_map(number).or_else(clients);
    let online = online.context("the answer has no player count")?;
    Ok(PlayerCount { server_id: String::new(), online, max: number("sv_maxclients"), names: Vec::new() })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn online(values: &str) -> Result<(u32, Option<u32>)> {
        let packet = [HEADER, b"infoResponse\n\\challenge\\1a", values.as_bytes()].concat();
        count(&packet, "1a").map(|count| (count.online, count.max))
    }

    #[test]
    fn bots_are_no_players() {
        assert_eq!(online("\\clients\\5\\g_humanplayers\\2\\sv_maxclients\\8").unwrap(), (2, Some(8)));
        assert_eq!(online("\\sv_maxclients\\16\\clients\\4\\bots\\3").unwrap(), (1, Some(16)));
        assert_eq!(online("\\clients\\3").unwrap(), (3, None));
        assert!(online("\\hostname\\x").is_err());
    }

    #[test]
    fn an_answer_to_another_query_is_no_count() {
        assert!(count(b"\xff\xff\xff\xffinfoResponse\n\\challenge\\2b\\clients\\0", "1a").is_err());
    }
}
