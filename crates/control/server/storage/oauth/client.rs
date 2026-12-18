//! The authorization code flow with PKCE against each drive, and refreshing access tokens.

use std::time::Duration;

use oauth2::basic::BasicClient;
use oauth2::{
    AuthType, AuthUrl, AuthorizationCode, ClientId, ClientSecret, CsrfToken, EndpointNotSet, EndpointSet,
    PkceCodeChallenge, PkceCodeVerifier, RedirectUrl, RefreshToken, Scope, TokenResponse, TokenUrl,
};
use voltrs::{Error, Result};

use super::providers::{DriveApp, LOOPBACK_ORIGIN, Return, offline_params, scopes};
use crate::app::ResultExt;
use crate::storage::domain::StorageKind;

type Client = BasicClient<EndpointSet, EndpointNotSet, EndpointNotSet, EndpointNotSet, EndpointSet>;

/// When a provider does not say how long a token lives; Google and Microsoft give an hour.
const DEFAULT_LIFETIME: Duration = Duration::from_secs(3600);

/// The consent page to send the browser to, and what the callback needs to finish.
pub struct Authorization {
    pub url: String,
    pub state: String,
    pub verifier: String,
}

/// What a token endpoint answered.
#[derive(Debug)]
pub struct Tokens {
    pub access_token: String,
    /// Present on the first exchange; on a refresh only when the provider rotates it.
    pub refresh_token: Option<String>,
    pub lifetime: Duration,
}

/// The drives with an OAuth app configured on this instance.
pub struct DriveApps {
    apps: Vec<DriveApp>,
    app_url: String,
    pub(crate) http: oauth2::reqwest::Client,
}

impl DriveApps {
    pub fn new(apps: Vec<DriveApp>, app_url: &str) -> Self {
        // Redirects stay off: following them during a token exchange would open the server to SSRF.
        let http = oauth2::reqwest::ClientBuilder::new()
            .redirect(oauth2::reqwest::redirect::Policy::none())
            .user_agent("demand")
            .timeout(Duration::from_secs(30))
            .build()
            .expect("the TLS backend is compiled in");
        Self { apps, app_url: app_url.trim_end_matches('/').to_owned(), http }
    }

    pub fn enabled(&self, kind: StorageKind) -> bool {
        self.app(kind).is_some()
    }

    /// How the drive's answer comes back; `None` when the drive has no app here.
    pub fn returns(&self, kind: StorageKind) -> Option<Return> {
        self.app(kind).map(|app| app.returns)
    }

    /// `<APP_URL>/storage/oauth/<drive>/callback`, as registered with the provider, or the same path on the
    /// loopback origin for a built-in desktop client.
    pub fn redirect_uri(&self, kind: StorageKind) -> String {
        let origin = match self.returns(kind) {
            Some(Return::Paste) => LOOPBACK_ORIGIN,
            _ => self.app_url.as_str(),
        };
        format!("{origin}/storage/oauth/{}/callback", kind.as_str())
    }

    pub fn authorize(&self, kind: StorageKind) -> Result<Authorization> {
        let (challenge, verifier) = PkceCodeChallenge::new_random_sha256();
        let client = self.client(kind)?;
        let mut request = client.authorize_url(CsrfToken::new_random).set_pkce_challenge(challenge);
        for scope in scopes(kind) {
            request = request.add_scope(Scope::new((*scope).to_owned()));
        }
        for (name, value) in offline_params(kind) {
            request = request.add_extra_param(*name, *value);
        }
        let (url, state) = request.url();
        Ok(Authorization { url: url.into(), state: state.secret().clone(), verifier: verifier.secret().clone() })
    }

    /// Trades the callback's code for tokens; a drive is useless without a refresh token.
    pub async fn exchange(&self, kind: StorageKind, code: String, verifier: String) -> Result<Tokens> {
        let answer = self
            .client(kind)?
            .exchange_code(AuthorizationCode::new(code))
            .set_pkce_verifier(PkceCodeVerifier::new(verifier))
            .request_async(&self.http)
            .await
            .map_err(|_| Error::bad_request("The provider refused the connection. Try again."))?;
        let tokens = tokens(&answer);
        if tokens.refresh_token.is_none() {
            return Err(Error::bad_request(
                "The provider gave no lasting access. Remove Demand from its connected apps and try again.",
            ));
        }
        Ok(tokens)
    }

    pub async fn refresh(&self, kind: StorageKind, refresh_token: &str) -> Result<Tokens> {
        let answer = self
            .client(kind)?
            .exchange_refresh_token(&RefreshToken::new(refresh_token.to_owned()))
            .request_async(&self.http)
            .await
            .map_err(|_| Error::bad_request("The drive refused access. Connect it again on the Storage page."))?;
        Ok(tokens(&answer))
    }

    fn app(&self, kind: StorageKind) -> Option<&DriveApp> {
        self.apps.iter().find(|app| app.kind == kind)
    }

    fn client(&self, kind: StorageKind) -> Result<Client> {
        let app = self.app(kind).ok_or_else(|| Error::bad_request(DISABLED))?;
        // Every drive accepts the secret in the body; Microsoft does not take HTTP Basic for all app types.
        Ok(BasicClient::new(ClientId::new(app.credentials.client_id.clone()))
            .set_client_secret(ClientSecret::new(app.credentials.client_secret.clone()))
            .set_auth_type(AuthType::RequestBody)
            .set_auth_uri(AuthUrl::new(app.auth_url.clone()).or_internal("invalid auth URL")?)
            .set_token_uri(TokenUrl::new(app.token_url.clone()).or_internal("invalid token URL")?)
            .set_redirect_uri(RedirectUrl::new(self.redirect_uri(kind)).or_internal("invalid redirect URI")?))
    }
}

fn tokens(answer: &oauth2::basic::BasicTokenResponse) -> Tokens {
    Tokens {
        access_token: answer.access_token().secret().clone(),
        refresh_token: answer.refresh_token().map(|token| token.secret().clone()),
        lifetime: answer.expires_in().unwrap_or(DEFAULT_LIFETIME),
    }
}

const DISABLED: &str = "This drive is not set up on this instance.";
