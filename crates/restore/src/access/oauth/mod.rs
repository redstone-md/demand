//! A cloud drive's access token: given with `--access-token`, or from a browser sign-in with the
//! authorization code flow and PKCE through a loopback redirect. The token lives only in memory.

mod loopback;
mod providers;

use std::time::Duration;

use anyhow::{Context, Result};
use oauth2::basic::BasicClient;
use oauth2::{
    AuthType, AuthUrl, AuthorizationCode, ClientId, ClientSecret, CsrfToken, PkceCodeChallenge, RedirectUrl, Scope,
    TokenResponse, TokenUrl,
};

use crate::cli::Credentials;
use crate::console::Prompter;
use loopback::Loopback;
use providers::Provider;

pub fn access_token(service: &str, credentials: &Credentials, prompter: &Prompter) -> Result<String> {
    if let Some(token) = &credentials.access_token {
        return Ok(token.clone());
    }
    let provider = Provider::find(service).with_context(|| format!("no sign-in for `{service}`"))?;
    let given_secret = || credentials.client_secret.clone().or_else(|| provider.env("CLIENT_SECRET"));
    let given = credentials.client_id.clone().or_else(|| provider.env("CLIENT_ID"));
    let (client_id, client_secret) = match (given, provider.builtin) {
        (Some(id), _) => (id, given_secret()),
        // The panel's built-in client: Drive's per-app scope lets only it see the folders the panel wrote.
        (None, Some(client)) => (client.client_id.to_owned(), Some(client.client_secret.to_owned())),
        (None, None) => {
            let id = prompter.text(
                "OAuth client id of the desktop app",
                None,
                &format!("--client-id, DEMAND_RESTORE_{}_CLIENT_ID or --access-token", provider.env_prefix),
            )?;
            (id, given_secret())
        }
    };
    SignIn { provider, client_id, client_secret }.run(credentials.redirect_port)
}

/// One browser sign-in against a drive's desktop app.
struct SignIn {
    provider: &'static Provider,
    client_id: String,
    /// Desktop apps are public clients; Google still issues a secret and wants it back.
    client_secret: Option<String>,
}

impl SignIn {
    fn run(self, port: u16) -> Result<String> {
        let loopback = Loopback::bind(port)?;
        let mut client = BasicClient::new(ClientId::new(self.client_id))
            .set_auth_type(AuthType::RequestBody)
            .set_auth_uri(AuthUrl::new(self.provider.auth_url.to_owned())?)
            .set_token_uri(TokenUrl::new(self.provider.token_url.to_owned())?)
            .set_redirect_uri(RedirectUrl::new(loopback.redirect_uri()?)?);
        if let Some(secret) = self.client_secret {
            client = client.set_client_secret(ClientSecret::new(secret));
        }
        let (challenge, verifier) = PkceCodeChallenge::new_random_sha256();
        let scopes = self.provider.scopes.iter().map(|scope| Scope::new((*scope).to_owned()));
        let (url, state) =
            client.authorize_url(CsrfToken::new_random).add_scopes(scopes).set_pkce_challenge(challenge).url();
        eprintln!("Sign in to the drive in your browser. If it does not open, visit:\n{url}");
        // The URL is printed either way, so a machine without a browser can sign in on another device.
        let _ = webbrowser::open(url.as_str());
        let code = loopback.code(state.secret())?;
        // Redirects stay off: following one during a token exchange would send the code elsewhere.
        let http = oauth2::reqwest::blocking::ClientBuilder::new()
            .redirect(oauth2::reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(30))
            .build()
            .context("cannot start the HTTP client")?;
        let answer = client
            .exchange_code(AuthorizationCode::new(code))
            .set_pkce_verifier(verifier)
            .request(&http)
            .map_err(|error| anyhow::anyhow!("the provider refused the sign-in: {error}"))?;
        eprintln!("Signed in.");
        Ok(answer.access_token().secret().clone())
    }
}
