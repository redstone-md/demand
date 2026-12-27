//! What an app reads before it asks for access: which server guards the MCP endpoint (RFC 9728) and how to ask
//! it (RFC 8414).

use voltrs::http::HeaderValue;
use voltrs::prelude::*;

use crate::connections::Connections;
use crate::connections::domain::Scope;

const RESOURCE: &str = "/.well-known/oauth-protected-resource";

fn scopes() -> [&'static str; 2] {
    Scope::ALL.map(Scope::as_str)
}

/// The `WWW-Authenticate` header of a refused MCP call, which tells the app where to start. `expired` marks a
/// token that no longer works.
pub fn challenge(ctx: &Ctx, expired: bool) -> HeaderValue {
    let issuer = ctx.state::<Connections>().service.issuer();
    let error = if expired { ", error=\"invalid_token\"" } else { "" };
    let scope = scopes().join(" ");
    let text =
        format!("Bearer realm=\"demand\", resource_metadata=\"{issuer}{RESOURCE}/mcp\", scope=\"{scope}\"{error}");
    HeaderValue::from_str(&text).unwrap_or(HeaderValue::from_static("Bearer realm=\"demand\""))
}

#[get("/.well-known/oauth-protected-resource")]
async fn resource_at_root(ctx: Ctx) -> Response {
    resource(&ctx)
}

#[get("/.well-known/oauth-protected-resource/mcp")]
async fn resource_at_path(ctx: Ctx) -> Response {
    resource(&ctx)
}

fn resource(ctx: &Ctx) -> Response {
    let service = &ctx.state::<Connections>().service;
    Response::json(&json!({
        "resource": service.resource(),
        "resource_name": "Demand",
        "authorization_servers": [service.issuer()],
        "scopes_supported": scopes(),
        "bearer_methods_supported": ["header"],
    }))
}

#[get("/.well-known/oauth-authorization-server")]
async fn authorization_server(ctx: Ctx) -> Response {
    let issuer = ctx.state::<Connections>().service.issuer();
    Response::json(&json!({
        "issuer": issuer,
        "authorization_endpoint": format!("{issuer}/oauth/authorize"),
        "token_endpoint": format!("{issuer}/oauth/token"),
        "registration_endpoint": format!("{issuer}/oauth/register"),
        "scopes_supported": scopes(),
        "response_types_supported": ["code"],
        "response_modes_supported": ["query"],
        "grant_types_supported": ["authorization_code", "refresh_token"],
        "token_endpoint_auth_methods_supported": ["none"],
        "code_challenge_methods_supported": ["S256"],
        "authorization_response_iss_parameter_supported": true,
    }))
}
