//! Palworld's REST API: `metrics` for the count and the limit, `players` for the names.
//! <https://docs.palworldgame.com/category/rest-api>

use std::net::SocketAddr;

use anyhow::Result;
use demand_protocol::v1::PlayerCount;
use serde::Deserialize;

use super::web;

const USER: &str = "admin";

#[derive(Deserialize)]
struct Metrics {
    currentplayernum: u32,
    maxplayernum: Option<u32>,
}

#[derive(Deserialize)]
struct Players {
    players: Vec<Player>,
}

#[derive(Deserialize)]
struct Player {
    name: String,
}

pub async fn query(address: SocketAddr, password: &str) -> Result<PlayerCount> {
    let client = web::client().build()?;
    let get = |what: &str| client.get(format!("http://{address}/v1/api/{what}")).basic_auth(USER, Some(password));
    let metrics: Metrics = web::json(get("metrics")).await?;
    let names = if metrics.currentplayernum > 0 {
        // The count stands without the names.
        web::json::<Players>(get("players")).await.map(|list| list.players).unwrap_or_default()
    } else {
        Vec::new()
    };
    Ok(PlayerCount {
        server_id: String::new(),
        online: metrics.currentplayernum,
        max: metrics.maxplayernum,
        names: names.into_iter().map(|player| player.name).filter(|name| !name.trim().is_empty()).collect(),
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use wiremock::matchers::{basic_auth, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;

    #[tokio::test]
    async fn counts_players_for_the_admin_only() {
        let game = MockServer::start().await;
        for (at, body) in [
            ("/v1/api/metrics", json!({"serverfps": 57, "currentplayernum": 1, "maxplayernum": 32, "uptime": 60})),
            ("/v1/api/players", json!({"players": [{"name": "Боб", "userId": "steam_0", "level": 1}]})),
        ] {
            Mock::given(path(at))
                .and(basic_auth("admin", "hunter2"))
                .respond_with(ResponseTemplate::new(200).set_body_json(body))
                .mount(&game)
                .await;
        }
        let count = query(*game.address(), "hunter2").await.unwrap();
        assert_eq!((count.online, count.max, count.names), (1, Some(32), vec!["Боб".to_owned()]));
        assert!(query(*game.address(), "wrong").await.is_err());
    }

    #[tokio::test]
    async fn an_answer_without_the_count_is_no_count() {
        let game = MockServer::start().await;
        let answer = ResponseTemplate::new(200).set_body_json(json!({"serverfps": 57}));
        Mock::given(path("/v1/api/metrics")).respond_with(answer).mount(&game).await;
        assert!(query(*game.address(), "hunter2").await.is_err());
    }
}
