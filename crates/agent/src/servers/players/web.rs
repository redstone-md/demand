//! JSON from the HTTP APIs of games.

use std::time::Duration;

use anyhow::{Context, Result, ensure};
use reqwest::redirect::Policy;
use reqwest::{Client, ClientBuilder, RequestBuilder};
use serde::de::DeserializeOwned;

const TIMEOUT: Duration = Duration::from_secs(5);
const MAX_ANSWER: usize = 1024 * 1024;

/// A client for a server's container: never through the machine's proxy, and never sent on to another address,
/// since requests carry the game's password.
pub fn client() -> ClientBuilder {
    Client::builder().timeout(TIMEOUT).no_proxy().redirect(Policy::none())
}

pub async fn json<T: DeserializeOwned>(request: RequestBuilder) -> Result<T> {
    let mut response = request.send().await.context("cannot reach the game's API")?;
    ensure!(response.status().is_success(), "the game's API answered {}", response.status());
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await? {
        body.extend(chunk);
        ensure!(body.len() <= MAX_ANSWER, "the answer of the game's API is too long");
    }
    serde_json::from_slice(&body).context("unexpected answer of the game's API")
}
