//! Calls to the Compute Engine REST API, the operations it answers changes with, and what its errors mean.

use std::time::Duration;

use reqwest::{Client, Method, StatusCode};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use tokio::time::Instant;

use super::auth::{GcpKey, TOKEN_URL, Tokens};
use crate::{ProviderError, Result};

const COMPUTE_URL: &str = "https://compute.googleapis.com/compute/v1";
const TIMEOUT: Duration = Duration::from_secs(30);
const POLL: Duration = Duration::from_secs(1);

pub struct Api {
    http: Client,
    tokens: Tokens,
    /// `…/projects/<project>`
    project: String,
}

/// A change under way: Google accepts it first and may still refuse it later.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Operation {
    name: String,
    status: String,
    error: Option<OperationErrors>,
}

#[derive(Debug, Deserialize)]
struct OperationErrors {
    #[serde(default)]
    errors: Vec<OperationError>,
}

#[derive(Debug, Deserialize)]
struct OperationError {
    #[serde(default)]
    code: String,
    #[serde(default)]
    message: String,
}

#[derive(Default, Deserialize)]
struct Refusal {
    #[serde(default)]
    error: RefusalBody,
}

#[derive(Default, Deserialize)]
struct RefusalBody {
    #[serde(default)]
    message: String,
    #[serde(default)]
    errors: Vec<RefusalReason>,
}

#[derive(Default, Deserialize)]
struct RefusalReason {
    #[serde(default)]
    reason: String,
}

impl Api {
    /// `endpoint` replaces both of Google's, for tests: tokens then come from `<endpoint>/token`.
    pub fn new(key: GcpKey, endpoint: Option<&str>) -> Result<Self> {
        let endpoint = endpoint.map(|endpoint| endpoint.trim_end_matches('/'));
        let token_url = endpoint.map_or_else(|| TOKEN_URL.to_owned(), |endpoint| format!("{endpoint}/token"));
        let base = endpoint.map_or_else(|| COMPUTE_URL.to_owned(), |endpoint| format!("{endpoint}/compute/v1"));
        let project = format!("{base}/projects/{}", key.project_id);
        let http = Client::builder().timeout(TIMEOUT).build().map_err(transport)?;
        Ok(Self { http, tokens: Tokens::new(key, token_url), project })
    }

    pub async fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        self.call(Method::GET, path, None).await
    }

    pub async fn post(&self, path: &str, body: Option<&Value>) -> Result<Operation> {
        self.call(Method::POST, path, body).await
    }

    pub async fn delete(&self, path: &str) -> Result<Operation> {
        self.call(Method::DELETE, path, None).await
    }

    async fn call<T: DeserializeOwned>(&self, method: Method, path: &str, body: Option<&Value>) -> Result<T> {
        let token = self.tokens.get(&self.http).await?;
        let mut request = self.http.request(method.clone(), format!("{}/{path}", self.project)).bearer_auth(token);
        if let Some(body) = body {
            request = request.json(body);
        } else if method == Method::POST {
            // Google refuses a POST without a length.
            request = request.header("Content-Length", "0").body("");
        }
        let answer = request.send().await.map_err(transport)?;
        let status = answer.status();
        if status.is_success() {
            return answer.json().await.map_err(transport);
        }
        let refusal: Refusal = answer.json().await.unwrap_or_default();
        Err(refused(status, refusal.error))
    }

    /// Follows an operation in `scope`, such as `zones/europe-west1-b`, for at most `limit`. One still running
    /// then counts as accepted: its outcome shows in the resource itself.
    pub async fn settle(&self, scope: &str, mut operation: Operation, limit: Duration) -> Result<()> {
        let deadline = Instant::now() + limit;
        while operation.status != "DONE" {
            if Instant::now() >= deadline {
                return Ok(());
            }
            tokio::time::sleep(POLL).await;
            operation = self.get(&format!("{scope}/operations/{}", operation.name)).await?;
        }
        match operation.error.and_then(|error| error.errors.into_iter().next()) {
            Some(error) => Err(failed(error)),
            None => Ok(()),
        }
    }
}

/// Sorts a refused call into what the owner can act on.
fn refused(status: StatusCode, body: RefusalBody) -> ProviderError {
    let reason = body.errors.first().map(|error| error.reason.as_str()).unwrap_or_default();
    let message = if body.message.is_empty() { status.to_string() } else { body.message };
    match (status, reason) {
        (_, "quotaExceeded") => ProviderError::Quota(message),
        (StatusCode::UNAUTHORIZED, _) => ProviderError::Denied(message),
        // Too many calls: neither the keys nor a quota of machines.
        (StatusCode::FORBIDDEN, "rateLimitExceeded" | "userRateLimitExceeded") => ProviderError::Api(message),
        (StatusCode::FORBIDDEN, _) => ProviderError::Denied(message),
        (StatusCode::NOT_FOUND, _) => ProviderError::Gone,
        _ => ProviderError::Api(message),
    }
}

/// Sorts the error an accepted operation ended with.
fn failed(error: OperationError) -> ProviderError {
    let message = if error.message.is_empty() { error.code.clone() } else { error.message };
    match error.code.as_str() {
        "QUOTA_EXCEEDED" => ProviderError::Quota(message),
        // Also `…_WITH_DETAILS`.
        code if code.starts_with("ZONE_RESOURCE_POOL_EXHAUSTED") => ProviderError::Capacity(message),
        "PERMISSIONS_ERROR" => ProviderError::Denied(message),
        _ => ProviderError::Api(message),
    }
}

pub fn transport(error: reqwest::Error) -> ProviderError {
    // Without the URL, which names the owner's project.
    ProviderError::Api(error.without_url().to_string())
}
