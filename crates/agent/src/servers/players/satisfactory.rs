//! Satisfactory's HTTPS API on the server's own port: `QueryServerState`, with the owner's API token, or as a
//! player signed in without a password when there is none.

use std::net::SocketAddr;

use anyhow::{Context, Result};
use demand_protocol::v1::PlayerCount;
use reqwest::Client;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use super::web;

#[derive(Deserialize)]
struct Answer<T> {
    data: T,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Login {
    authentication_token: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Report {
    server_game_state: State,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct State {
    num_connected_players: u32,
    player_limit: Option<u32>,
}

pub async fn query(address: SocketAddr, token: Option<&str>) -> Result<PlayerCount> {
    // The server makes its own certificate, and the request never leaves the machine.
    let client = web::client().danger_accept_invalid_certs(true).build()?;
    count(&client, &format!("https://{address}/api/v1"), token).await
}

async fn count(client: &Client, api: &str, token: Option<&str>) -> Result<PlayerCount> {
    let token = match token {
        Some(token) => token.to_owned(),
        None => {
            let login = json!({"function": "PasswordlessLogin", "data": {"minimumPrivilegeLevel": "Client"}});
            let login: Login = call(client, api, None, &login).await.context("the server wants an API token")?;
            login.authentication_token
        }
    };
    let report: Report = call(client, api, Some(&token), &json!({"function": "QueryServerState"})).await?;
    let state = report.server_game_state;
    Ok(PlayerCount { online: state.num_connected_players, max: state.player_limit, ..PlayerCount::default() })
}

async fn call<T: DeserializeOwned>(client: &Client, api: &str, token: Option<&str>, body: &Value) -> Result<T> {
    let mut request = client.post(api).json(body);
    if let Some(token) = token {
        request = request.bearer_auth(token);
    }
    Ok(web::json::<Answer<T>>(request).await?.data)
}

#[cfg(test)]
mod tests {
    use wiremock::matchers::{bearer_token, body_partial_json, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;

    /// A server whose state needs the token `known`, which a sign-in without a password gives if `open`.
    async fn server(open: bool) -> MockServer {
        let game = MockServer::start().await;
        let login = if open {
            json!({"data": {"authenticationToken": "known"}})
        } else {
            json!({"errorCode": "passwordless_login_not_possible"})
        };
        let state = json!({"data": {"serverGameState": {"numConnectedPlayers": 2, "playerLimit": 4, "techTier": 0}}});
        let function = |name: &str| Mock::given(path("/api/v1")).and(body_partial_json(json!({"function": name})));
        function("PasswordlessLogin").respond_with(ResponseTemplate::new(200).set_body_json(login)).mount(&game).await;
        function("QueryServerState")
            .and(bearer_token("known"))
            .respond_with(ResponseTemplate::new(200).set_body_json(state))
            .mount(&game)
            .await;
        game
    }

    #[tokio::test]
    async fn counts_with_a_token_and_without_one_only_on_an_open_server() {
        let client = web::client().build().unwrap();
        let ask = async |game: &MockServer, token| count(&client, &format!("{}/api/v1", game.uri()), token).await;
        let (open, closed) = (server(true).await, server(false).await);
        assert_eq!(ask(&open, None).await.unwrap().online, 2);
        assert_eq!(ask(&closed, Some("known")).await.unwrap().max, Some(4));
        assert!(ask(&closed, None).await.is_err());
        assert!(ask(&closed, Some("stale")).await.is_err());
    }
}
