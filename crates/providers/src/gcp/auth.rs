//! Access tokens for a service account: a JWT signed with its key is traded for a token that lives an hour.

use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use jsonwebtoken::{Algorithm, EncodingKey, Header, encode};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;

use super::api::transport;
use crate::{ProviderError, Result};

const SCOPE: &str = "https://www.googleapis.com/auth/compute";
const GRANT: &str = "urn:ietf:params:oauth:grant-type:jwt-bearer";
/// Google's token endpoint. The key file names one too, but a pasted file must not choose where Demand
/// sends requests.
pub const TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
/// The longest Google accepts.
const ASSERTION_SECONDS: u64 = 3_600;
/// A token is replaced this long before it ends, so none expires on its way.
const MARGIN: Duration = Duration::from_secs(120);

/// A service account's key, from the JSON file Google Cloud creates.
#[derive(Clone, Deserialize)]
pub struct GcpKey {
    pub project_id: String,
    pub client_email: String,
    private_key: String,
    #[serde(default)]
    private_key_id: Option<String>,
    #[serde(rename = "type")]
    kind: String,
}

impl GcpKey {
    /// Reads the key file and checks it as far as possible without asking Google.
    pub fn parse(json: &str) -> Result<Self> {
        let key: Self = serde_json::from_str(json).map_err(|_| unsupported(NOT_A_KEY))?;
        // The project becomes part of URLs.
        let project = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || "-:.".contains(c);
        if key.kind != "service_account" || key.project_id.is_empty() || !key.project_id.chars().all(project) {
            return Err(unsupported(NOT_A_KEY));
        }
        key.signer()?;
        Ok(key)
    }

    fn signer(&self) -> Result<EncodingKey> {
        EncodingKey::from_rsa_pem(self.private_key.as_bytes()).map_err(|_| unsupported(NOT_A_KEY))
    }

    fn assertion(&self) -> Result<String> {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_secs());
        let claims =
            Claims { iss: &self.client_email, scope: SCOPE, aud: TOKEN_URL, iat: now, exp: now + ASSERTION_SECONDS };
        let header = Header { kid: self.private_key_id.clone(), ..Header::new(Algorithm::RS256) };
        encode(&header, &claims, &self.signer()?)
            .map_err(|error| ProviderError::Api(format!("cannot sign with the service account key: {error}")))
    }
}

const NOT_A_KEY: &str = "This is not a service account key. Paste the whole JSON file.";

fn unsupported(message: &str) -> ProviderError {
    ProviderError::Unsupported(message.to_owned())
}

#[derive(Serialize)]
struct Claims<'a> {
    iss: &'a str,
    scope: &'a str,
    aud: &'a str,
    iat: u64,
    exp: u64,
}

#[derive(Deserialize)]
struct Issued {
    access_token: String,
    expires_in: u64,
}

#[derive(Default, Deserialize)]
struct Refusal {
    #[serde(default)]
    error: String,
    #[serde(default)]
    error_description: String,
}

/// The current access token, replaced shortly before it ends.
pub struct Tokens {
    key: GcpKey,
    url: String,
    current: Mutex<Option<(String, Instant)>>,
}

impl Tokens {
    pub fn new(key: GcpKey, url: String) -> Self {
        Self { key, url, current: Mutex::new(None) }
    }

    pub async fn get(&self, http: &Client) -> Result<String> {
        let mut current = self.current.lock().await;
        if let Some((token, until)) = current.as_ref()
            && Instant::now() < *until
        {
            return Ok(token.clone());
        }
        let form = [("grant_type", GRANT), ("assertion", &self.key.assertion()?)];
        let answer = http.post(&self.url).form(&form).send().await.map_err(transport)?;
        if !answer.status().is_success() {
            let refusal: Refusal = answer.json().await.unwrap_or_default();
            // `invalid_grant`: the key was deleted, or the account disabled.
            return Err(ProviderError::Denied(format!("{} {}", refusal.error, refusal.error_description)));
        }
        let issued: Issued = answer.json().await.map_err(transport)?;
        let life = Duration::from_secs(issued.expires_in).saturating_sub(MARGIN);
        *current = Some((issued.access_token.clone(), Instant::now() + life));
        Ok(issued.access_token)
    }
}
