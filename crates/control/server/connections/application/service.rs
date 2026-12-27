//! Registration of apps, the person's approval, and the list in the settings.

use std::sync::Arc;

use url::Url;
use voltrs::{Error, Result};

use super::pkce;
use super::refusal::Refusal;
use super::tokens::REFRESH_TTL;
use crate::app::now;
use crate::auth::application::secrets::{digest, random_token};
use crate::connections::domain::{Client, ConnectedApp, ConnectionRepository, Grant, Scope, redirects};

const CODE_TTL: i64 = 5 * 60;
const MAX_NAME: usize = 60;
const MAX_REDIRECTS: usize = 10;
const MAX_STATE: usize = 2000;
const MAX_APPS: usize = 50;

/// What an app says about itself when it registers.
pub struct Registration {
    pub name: Option<String>,
    pub redirect_uris: Vec<String>,
}

/// An authorization request as it arrives in the address of the consent page.
#[derive(Clone, Default)]
pub struct Asked {
    pub client_id: String,
    pub redirect_uri: String,
    pub response_type: String,
    pub code_challenge: String,
    pub code_challenge_method: String,
    pub state: Option<String>,
    pub scope: Option<String>,
    pub resource: Option<String>,
}

pub struct ConnectionService {
    pub(super) repository: Arc<dyn ConnectionRepository>,
    issuer: String,
}

impl ConnectionService {
    pub fn new(repository: Arc<dyn ConnectionRepository>, issuer: String) -> Self {
        Self { repository, issuer }
    }

    /// The panel's own address, which names it as the authorization server.
    pub fn issuer(&self) -> &str {
        &self.issuer
    }

    /// The address of the MCP endpoint, the one thing the tokens open.
    pub fn resource(&self) -> String {
        format!("{}/mcp", self.issuer)
    }

    pub async fn register(&self, registration: Registration) -> Result<Client, Refusal> {
        let uris = registration.redirect_uris;
        if uris.is_empty() || uris.len() > MAX_REDIRECTS || !uris.iter().all(|uri| redirects::acceptable(uri)) {
            return Err(Refusal::Invalid(
                "invalid_redirect_uri",
                "redirect_uris must be 1 to 10 https addresses, or http ones on localhost",
            ));
        }
        let at = now();
        self.repository.tidy(at, at - REFRESH_TTL).await?;
        let name = plain_name(&registration.name.unwrap_or_default());
        let client = Client {
            id: format!("dmd_app_{}", random_token()),
            name: if name.is_empty() { redirects::host(&uris[0]) } else { name },
            redirect_uris: uris,
            created_at: at,
        };
        self.repository.add_client(&client).await?;
        Ok(client)
    }

    /// Checks a request and returns the app with the widest access it asks for.
    pub async fn check(&self, asked: &Asked) -> Result<(Client, Scope), Refusal> {
        let client = self.repository.client(&asked.client_id).await?.ok_or(Refusal::Invalid(
            "invalid_client",
            "This app is not registered here any more. Remove the connection in the app and add it again.",
        ))?;
        if !client.redirect_uris.iter().any(|uri| redirects::matches(uri, &asked.redirect_uri)) {
            return Err(Refusal::Invalid("invalid_request", "The app gave an address it did not register."));
        }
        if asked.response_type != "code"
            || asked.code_challenge_method != "S256"
            || !pkce::is_challenge(&asked.code_challenge)
            || asked.state.as_ref().is_some_and(|state| state.len() > MAX_STATE)
        {
            return Err(Refusal::Invalid("invalid_request", "The app sent a request this panel does not understand."));
        }
        self.check_resource(asked.resource.as_deref())?;
        let scopes = asked.scope.as_deref().unwrap_or_default();
        let named: Vec<Scope> = scopes.split_whitespace().filter_map(Scope::parse).collect();
        // An app that names no scope of ours leaves the choice to the person.
        let widest = if named.is_empty() || named.contains(&Scope::Manage) { Scope::Manage } else { Scope::View };
        Ok((client, widest))
    }

    /// Refuses a token for some other server. Clients name this one by its MCP address or by its site.
    pub(super) fn check_resource(&self, resource: Option<&str>) -> Result<(), Refusal> {
        match resource.map(|resource| resource.trim_end_matches('/')) {
            None | Some("") => Ok(()),
            Some(named) if named.eq_ignore_ascii_case(&self.issuer) => Ok(()),
            Some(named) if named.eq_ignore_ascii_case(&self.resource()) => Ok(()),
            Some(_) => Err(Refusal::Invalid("invalid_target", "The app asked for access to another server.")),
        }
    }

    /// Approves a request and returns the address that takes the one-time code to the app.
    pub async fn approve(&self, user_id: &str, asked: &Asked, scope: Scope) -> Result<String, Refusal> {
        let (client, widest) = self.check(asked).await?;
        if scope == Scope::Manage && widest == Scope::View {
            return Err(Refusal::Invalid("invalid_scope", "The app asked only to view."));
        }
        if self.repository.for_user(user_id).await?.len() >= MAX_APPS {
            return Err(Refusal::Failed(Error::bad_request("Disconnect an app first: an account holds at most 50.")));
        }
        let code = random_token();
        let at = now();
        let grant = Grant {
            id: uuid::Uuid::now_v7().to_string(),
            user_id: user_id.to_owned(),
            client_id: client.id,
            client_name: client.name,
            scope,
            redirect_uri: asked.redirect_uri.clone(),
            code_hash: digest(&code),
            code_challenge: asked.code_challenge.clone(),
            code_expires_at: at + CODE_TTL,
            tokens: None,
            created_at: at,
            last_used_at: None,
        };
        self.repository.add_grant(&grant).await?;
        self.answer(asked, ("code", &code))
    }

    /// The address that tells the app the person said no.
    pub async fn decline(&self, asked: &Asked) -> Result<String, Refusal> {
        self.check(asked).await?;
        self.answer(asked, ("error", "access_denied"))
    }

    fn answer(&self, asked: &Asked, (name, value): (&str, &str)) -> Result<String, Refusal> {
        let mut url = Url::parse(&asked.redirect_uri)
            .map_err(|_| Refusal::Invalid("invalid_request", "The app gave an address it did not register."))?;
        {
            let mut query = url.query_pairs_mut();
            query.append_pair(name, value);
            if let Some(state) = &asked.state {
                query.append_pair("state", state);
            }
            // Names who answers, so an app that talks to several servers cannot mix them up (RFC 9207).
            query.append_pair("iss", &self.issuer);
        }
        Ok(url.into())
    }

    pub async fn list(&self, user_id: &str) -> Result<Vec<ConnectedApp>> {
        let at = now();
        let grants = self.repository.for_user(user_id).await?;
        let live = grants.into_iter().filter(|g| g.tokens.as_ref().is_some_and(|t| t.refresh_expires_at > at));
        Ok(live
            .map(|grant| ConnectedApp {
                id: grant.id,
                name: grant.client_name,
                host: redirects::host(&grant.redirect_uri),
                scope: grant.scope,
                created_at: grant.created_at,
                last_used_at: grant.last_used_at,
            })
            .collect())
    }

    pub async fn disconnect(&self, user_id: &str, id: &str) -> Result<()> {
        self.repository.delete(user_id, id).await
    }

    pub async fn forget_user(&self, user_id: &str) -> Result<()> {
        self.repository.delete_for_user(user_id).await
    }
}

/// A name without line breaks, invisible characters and changes of text direction, which could dress up the
/// question the person answers.
fn plain_name(name: &str) -> String {
    let hidden = |c: char| {
        c.is_control()
            || matches!(c, '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}')
    };
    name.chars().filter(|c| !hidden(*c)).take(MAX_NAME).collect::<String>().trim().to_owned()
}
