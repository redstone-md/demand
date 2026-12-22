//! Requests to `api.curseforge.com`, called only from the control plane so the key and the pace live in one
//! place. Its terms (<https://support.curseforge.com/support/solutions/articles/9000207405>) forbid keeping
//! what it answers, so nothing is cached; identical requests that run at the same time share one answer.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use reqwest::header::{HeaderValue, LOCATION, RETRY_AFTER};
use reqwest::{Client, RequestBuilder, Response, StatusCode, redirect};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use tokio::sync::{OnceCell, Semaphore};

use crate::curseforge::domain::Pagination;

const API: &str = "https://api.curseforge.com";
const USER_AGENT: &str = concat!("redstone-md/demand/", env!("CARGO_PKG_VERSION"), " (github.com/redstone-md/demand)");
const TIMEOUT: Duration = Duration::from_secs(20);
/// CurseForge publishes no limit and answers 429 or 403 to bursts, so requests go a few at a time.
const PARALLEL: usize = 8;
const MAX_WAIT: Duration = Duration::from_secs(30);

/// Why the API gave no answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ApiError {
    /// The key is not valid.
    Refused,
    NotFound,
    Unreachable,
}

/// What the API wraps every answer in; `pagination` is empty for single records.
#[derive(Deserialize)]
pub struct Answer<T> {
    pub data: T,
    #[serde(default)]
    pub pagination: Pagination,
}

/// An answer on its way, for everyone who asked the same meanwhile.
type Pending = Arc<OnceCell<Result<Arc<Value>, ApiError>>>;

pub struct Api {
    http: Client,
    base: String,
    slots: Semaphore,
    pending: Mutex<HashMap<String, Pending>>,
}

impl Api {
    /// The official API, or a fake of it at `base`.
    pub fn new(base: Option<&str>) -> Self {
        let http = Client::builder().user_agent(USER_AGENT).timeout(TIMEOUT).redirect(redirect::Policy::none());
        Self {
            http: http.build().unwrap_or_default(),
            base: base.unwrap_or(API).trim_end_matches('/').to_owned(),
            slots: Semaphore::new(PARALLEL),
            pending: Mutex::default(),
        }
    }

    /// Whether the API accepts `key`.
    pub async fn check(&self, key: &str) -> Result<(), ApiError> {
        let url = format!("{}/v1/games/{}", self.base, crate::curseforge::domain::GAME_ID);
        self.send(key, || self.http.get(&url)).await.map(drop)
    }

    pub async fn get<T: DeserializeOwned>(
        &self,
        key: &str,
        path: &str,
        query: &[(&str, String)],
    ) -> Result<Answer<T>, ApiError> {
        let url = format!("{}{path}", self.base);
        self.shared(key, format!("{path}?{query:?}"), || self.http.get(&url).query(query)).await
    }

    pub async fn post<T: DeserializeOwned>(&self, key: &str, path: &str, body: &Value) -> Result<T, ApiError> {
        let url = format!("{}{path}", self.base);
        Ok(self.shared(key, format!("{path} {body}"), || self.http.post(&url).json(body)).await?.data)
    }

    /// Where `url` of CurseForge's download host leads. The host wants the key, which must not leave the
    /// control plane, so agents get the address behind the redirect.
    pub async fn follow(&self, key: &str, url: &str) -> Result<String, ApiError> {
        let _slot = self.slots.acquire().await.map_err(|_| ApiError::Unreachable)?;
        let request = self.http.head(url).header("x-api-key", secret(key)?);
        let response = request.send().await.map_err(|_| ApiError::Unreachable)?;
        match response.status() {
            status if status.is_redirection() => {
                let location = response.headers().get(LOCATION).and_then(|value| value.to_str().ok());
                Ok(location.filter(|location| location.starts_with("https://")).unwrap_or(url).to_owned())
            }
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => Err(ApiError::Refused),
            StatusCode::NOT_FOUND => Err(ApiError::NotFound),
            status if status.is_success() => Ok(url.to_owned()),
            _ => Err(ApiError::Unreachable),
        }
    }

    async fn shared<T: DeserializeOwned>(
        &self,
        key: &str,
        name: String,
        request: impl Fn() -> RequestBuilder,
    ) -> Result<Answer<T>, ApiError> {
        let entry = self.pending().entry(name.clone()).or_default().clone();
        let value = entry
            .get_or_init(|| async {
                let answer = self.send(key, request).await?;
                answer.json().await.map(Arc::new).map_err(|_| ApiError::Unreachable)
            })
            .await
            .clone();
        let mut pending = self.pending();
        // Someone may have asked again since, which is a new entry under the same name.
        if pending.get(&name).is_some_and(|current| Arc::ptr_eq(current, &entry)) {
            pending.remove(&name);
        }
        drop(pending);
        Answer::deserialize(value?.as_ref()).map_err(|_| ApiError::Unreachable)
    }

    fn pending(&self) -> std::sync::MutexGuard<'_, HashMap<String, Pending>> {
        self.pending.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Sends a request, waiting once when the API asks to slow down.
    async fn send(&self, key: &str, request: impl Fn() -> RequestBuilder) -> Result<Response, ApiError> {
        let _slot = self.slots.acquire().await.map_err(|_| ApiError::Unreachable)?;
        for attempt in 0..2 {
            let request = request().header("x-api-key", secret(key)?);
            let response = request.send().await.map_err(|_| ApiError::Unreachable)?;
            match response.status() {
                StatusCode::TOO_MANY_REQUESTS if attempt == 0 => {
                    let wait = response.headers().get(RETRY_AFTER).and_then(|value| value.to_str().ok()?.parse().ok());
                    tokio::time::sleep(Duration::from_secs(wait.unwrap_or(3)).min(MAX_WAIT)).await;
                }
                StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => return Err(ApiError::Refused),
                StatusCode::NOT_FOUND => return Err(ApiError::NotFound),
                status if status.is_success() => return Ok(response),
                _ => return Err(ApiError::Unreachable),
            }
        }
        Err(ApiError::Unreachable)
    }
}

/// The key as a header that is left out of logs.
fn secret(key: &str) -> Result<HeaderValue, ApiError> {
    let mut value = HeaderValue::from_str(key).map_err(|_| ApiError::Refused)?;
    value.set_sensitive(true);
    Ok(value)
}
