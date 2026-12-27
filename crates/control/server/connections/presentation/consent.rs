//! The page where a person lets an app in or turns it away, and the list of apps in the settings.
//!
//! A wrong request is explained on the page and never sent back to the app: anyone can register an app, so a
//! redirect without the person's click would make this panel's address lead anywhere.

use voltrs::prelude::*;

use crate::app::page_query;
use crate::auth::domain::User;
use crate::auth::presentation::guards::{browser_session, current_user, resolve};
use crate::connections::Connections;
use crate::connections::application::{Asked, Refusal};
use crate::connections::domain::{Scope, redirects};

/// The parameters of the page's address, sent back with the decision and checked again.
#[model]
#[derive(Clone)]
pub struct ConnectionRequest {
    pub client_id: String,
    pub redirect_uri: String,
    pub response_type: String,
    pub code_challenge: String,
    pub code_challenge_method: String,
    pub state: Option<String>,
    pub scope: Option<String>,
    pub resource: Option<String>,
}

#[model]
pub struct AskingApp {
    pub name: String,
    /// The site the access goes to.
    pub host: String,
    /// The access goes to a program on the person's own computer.
    pub local: bool,
    /// Whether the app asks for more than viewing.
    pub manage: bool,
}

#[model]
struct ConsentPage {
    request: ConnectionRequest,
    /// `None` when the request is wrong; `problem` says why.
    app: Option<AskingApp>,
    problem: Option<String>,
    viewer: Option<User>,
    /// This page's own address, to come back to after switching the account.
    here: String,
}

#[model]
pub struct ApproveApp {
    pub access: Scope,
    #[serde(flatten)]
    pub request: ConnectionRequest,
}

#[model]
pub struct DisconnectApp {
    pub id: String,
}

impl ConnectionRequest {
    /// The page's address with this request.
    fn address(&self) -> String {
        let page = "/oauth/authorize?".to_owned();
        let mut query = url::form_urlencoded::Serializer::for_suffix(page.clone(), page.len());
        query.append_pair("client_id", &self.client_id).append_pair("redirect_uri", &self.redirect_uri);
        query.append_pair("response_type", &self.response_type).append_pair("code_challenge", &self.code_challenge);
        query.append_pair("code_challenge_method", &self.code_challenge_method);
        for (name, value) in [("state", &self.state), ("scope", &self.scope), ("resource", &self.resource)] {
            if let Some(value) = value {
                query.append_pair(name, value);
            }
        }
        query.finish()
    }
}

impl From<ConnectionRequest> for Asked {
    fn from(request: ConnectionRequest) -> Self {
        Self {
            client_id: request.client_id,
            redirect_uri: request.redirect_uri,
            response_type: request.response_type,
            code_challenge: request.code_challenge,
            code_challenge_method: request.code_challenge_method,
            // An empty field of the form is a parameter the app did not send.
            state: request.state.filter(|state| !state.is_empty()),
            scope: request.scope.filter(|scope| !scope.is_empty()),
            resource: request.resource.filter(|resource| !resource.is_empty()),
        }
    }
}

#[loader("/oauth/authorize")]
async fn consent_page(ctx: Ctx) -> Result<ConsentPage> {
    let text = |name| page_query(&ctx, name).unwrap_or_default();
    let request = ConnectionRequest {
        client_id: text("client_id"),
        redirect_uri: text("redirect_uri"),
        response_type: text("response_type"),
        code_challenge: text("code_challenge"),
        code_challenge_method: text("code_challenge_method"),
        state: page_query(&ctx, "state"),
        scope: page_query(&ctx, "scope"),
        resource: page_query(&ctx, "resource"),
    };
    let viewer = resolve(&ctx).await?.map(|(_, user)| user);
    let (client, widest) = match ctx.state::<Connections>().service.check(&request.clone().into()).await {
        Ok(found) => found,
        Err(Refusal::Invalid(_, problem)) => {
            return Ok(ConsentPage {
                here: request.address(),
                request,
                app: None,
                problem: Some(problem.into()),
                viewer,
            });
        }
        Err(Refusal::Failed(error)) => return Err(error),
    };
    // The person signs in first and comes back to the same question.
    if viewer.is_none() {
        let next = request.address();
        let next: String = url::form_urlencoded::byte_serialize(next.as_bytes()).collect();
        return Err(redirect(format!("/sign-in?next={next}")));
    }
    let app = AskingApp {
        name: client.name,
        host: redirects::host(&request.redirect_uri),
        local: redirects::local(&request.redirect_uri),
        manage: widest == Scope::Manage,
    };
    Ok(ConsentPage { here: request.address(), request, app: Some(app), problem: None, viewer })
}

#[action(guard = browser_session)]
async fn approve_app(ctx: Ctx, input: ApproveApp) -> Result<()> {
    let user = current_user(&ctx)?;
    let location = ctx.state::<Connections>().service.approve(&user.id, &input.request.into(), input.access).await;
    Err(redirect(location.map_err(explained)?))
}

#[action(guard = browser_session)]
async fn decline_app(ctx: Ctx, input: ConnectionRequest) -> Result<()> {
    let location = ctx.state::<Connections>().service.decline(&input.into()).await;
    Err(redirect(location.map_err(explained)?))
}

#[action(guard = browser_session)]
async fn disconnect_app(ctx: Ctx, input: DisconnectApp) -> Result<()> {
    let user = current_user(&ctx)?;
    ctx.state::<Connections>().service.disconnect(&user.id, &input.id).await?;
    ctx.revalidate_path("/settings");
    Ok(())
}

fn explained(refusal: Refusal) -> Error {
    match refusal {
        Refusal::Invalid(_, problem) => Error::bad_request(problem),
        Refusal::Failed(error) => error,
    }
}
