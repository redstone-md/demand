//! ARK: Survival Ascended: `ListPlayers` over RCON, one player a line as `0. Name, id`.

use std::net::SocketAddr;

use anyhow::{Context, Result, ensure};
use demand_protocol::v1::PlayerCount;

use super::rcon;

const COMMAND: &str = "ListPlayers";
const NOBODY: &str = "No Players Connected";

pub async fn query(address: SocketAddr, password: &str) -> Result<PlayerCount> {
    count(&rcon::run(address, password, COMMAND).await?)
}

/// Every line has to be the next player: an answer that is cut short or says something else is no count.
fn count(answer: &str) -> Result<PlayerCount> {
    if answer.trim() == NOBODY {
        return Ok(PlayerCount::default());
    }
    let names: Vec<String> = answer
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .enumerate()
        .map(|(at, line)| player(at, line).with_context(|| format!("unexpected line {} of ListPlayers", at + 1)))
        .collect::<Result<_>>()?;
    ensure!(!names.is_empty(), "ListPlayers answered nothing");
    Ok(PlayerCount { online: u32::try_from(names.len())?, names, ..PlayerCount::default() })
}

fn player(at: usize, line: &str) -> Option<String> {
    let (name, id) = line.strip_prefix(&format!("{at}. "))?.rsplit_once(", ")?;
    let known = id.len() >= 16 && id.chars().all(|c| c.is_ascii_alphanumeric());
    known.then(|| name.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "0002a1b2c3d4e5f60718293a4b5c6d7e";

    #[tokio::test]
    async fn counts_the_players_rcon_lists() {
        let list = format!("0. Bob, {ID} \n1. a, b, {ID} \n ");
        let address = rcon::tests::server(vec![list]).await;
        let count = query(address, rcon::tests::PASSWORD).await.unwrap();
        assert_eq!((count.online, count.names), (2, vec!["Bob".to_owned(), "a, b".to_owned()]));
    }

    #[test]
    fn only_the_games_own_words_mean_nobody() {
        assert_eq!(count("No Players Connected \n ").unwrap().online, 0);
        for unsure in ["", "Server received, But no response!!", "0. Bob, 0002a1", &format!("1. Bob, {ID}")] {
            assert!(count(unsure).is_err(), "{unsure:?}");
        }
    }
}
