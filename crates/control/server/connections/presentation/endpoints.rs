//! The two addresses apps call themselves: registration (RFC 7591) and the exchange of codes and refresh tokens.

use std::collections::HashMap;

use serde::Deserialize;
use voltrs::http::{HeaderValue, header};
use voltrs::prelude::*;

use crate::auth::presentation::limits::RateLimit;
use crate::connections::Connections;
use crate::connections::application::{ExchangeCode, Refusal, Registration, TokenPair};

const REGISTER: RateLimit = RateLimit::new("oauth-register", 20, 600);
const MAX_BODY: usize = 16 * 1024;

#[derive(Deserialize)]
struct ClientMetadata {
    client_name: Option<String>,
    #[serde(default)]
    redirect_uris: Vec<String>,
}

/// The fields of an urlencoded body. A missing one reads as empty and is refused as a wrong one.
struct Fields(HashMap<String, String>);

impl Fields {
    fn read(ctx: &Ctx) -> Self {
        Self(url::form_urlencoded::parse(ctx.body()).into_owned().collect())
    }

    fn get(&self, name: &str) -> &str {
        self.0.get(name).map(String::as_str).unwrap_or_default()
    }
}

#[post("/oauth/register")]
async fn register(ctx: Ctx) -> Response {
    if let Err(error) = REGISTER.check(&ctx).await {
        return refused(Refusal::Failed(error));
    }
    let metadata = Some(ctx.body()).filter(|body| body.len() <= MAX_BODY);
    let Some(metadata) = metadata.and_then(|body| serde_json::from_slice::<ClientMetadata>(body).ok()) else {
        return refused(Refusal::Invalid("invalid_client_metadata", "send the app's metadata as a small JSON object"));
    };
    let registration = Registration { name: metadata.client_name, redirect_uris: metadata.redirect_uris };
    match ctx.state::<Connections>().service.register(registration).await {
        Ok(client) => private(Response::json(&json!({
            "client_id": client.id,
            "client_id_issued_at": client.created_at,
            "client_name": client.name,
            "redirect_uris": client.redirect_uris,
            "grant_types": ["authorization_code", "refresh_token"],
            "response_types": ["code"],
            "token_endpoint_auth_method": "none",
        })))
        .status(StatusCode::CREATED),
        Err(refusal) => refused(refusal),
    }
}

#[post("/oauth/token")]
async fn token(ctx: Ctx) -> Response {
    let input = Fields::read(&ctx);
    let service = &ctx.state::<Connections>().service;
    let resource = Some(input.get("resource"));
    let issued = match input.get("grant_type") {
        "authorization_code" => {
            let spend = ExchangeCode {
                code: input.get("code"),
                client_id: input.get("client_id"),
                redirect_uri: input.get("redirect_uri"),
                verifier: input.get("code_verifier"),
                resource,
            };
            service.exchange(spend).await
        }
        "refresh_token" => service.refresh(input.get("refresh_token"), input.get("client_id"), resource).await,
        _ => Err(Refusal::Invalid("unsupported_grant_type", "use authorization_code or refresh_token")),
    };
    match issued {
        Ok(TokenPair { access, refresh, expires_in, scope }) => private(Response::json(&json!({
            "access_token": access,
            "token_type": "Bearer",
            "expires_in": expires_in,
            "refresh_token": refresh,
            "scope": scope.granted(),
        }))),
        Err(refusal) => refused(refusal),
    }
}

fn refused(refusal: Refusal) -> Response {
    let (status, code, text) = match &refusal {
        Refusal::Invalid(code, text) => (StatusCode::BAD_REQUEST, *code, *text),
        Refusal::Failed(error) if error.status() == StatusCode::TOO_MANY_REQUESTS => {
            (error.status(), "temporarily_unavailable", "too many attempts, try again in a few minutes")
        }
        Refusal::Failed(error) => {
            voltrs::log::error(&format!("an app's request failed: {}", error.message()));
            (StatusCode::INTERNAL_SERVER_ERROR, "server_error", "the panel could not answer, try again")
        }
    };
    private(Response::json(&json!({ "error": code, "error_description": text }))).status(status)
}

/// Answers with secrets stay out of every cache.
fn private(response: Response) -> Response {
    response.header(header::CACHE_CONTROL, HeaderValue::from_static("no-store"))
}
