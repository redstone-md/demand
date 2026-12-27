//! `/mcp`: requests are POSTed and answered with JSON. This server opens no event stream and keeps no
//! session, so GET and DELETE are refused, as the Streamable HTTP transport allows.

use voltrs::http::{HeaderValue, header};
use voltrs::prelude::*;

use super::catalogue::Catalogue;
use super::protocol::answer;
use crate::auth::presentation::guards::signed_in;
use crate::connections::domain::Scope;
use crate::connections::presentation::challenge;

#[post("/mcp")]
async fn call(ctx: Ctx) -> Response {
    // The guard runs here rather than in the attribute, so a refusal can tell the client how to get a token.
    if let Err(error) = signed_in(&ctx).await {
        let refused = Response::json(&json!({ "error": error.message() })).status(error.status());
        return match error.status() {
            StatusCode::UNAUTHORIZED => {
                let expired = ctx.header("authorization").is_some();
                refused.header(header::WWW_AUTHENTICATE, challenge(&ctx, expired))
            }
            _ => refused,
        };
    }
    // Only a connected app carries a scope; a browser session or an API token has its account's full access.
    let scope = ctx.extension::<Scope>().unwrap_or(Scope::Manage);
    match answer(ctx.body(), &Catalogue { ctx: &ctx, scope }).await {
        Some(reply) => Response::json(&reply),
        None => Response::empty(StatusCode::ACCEPTED),
    }
}

#[get("/mcp")]
async fn stream(_ctx: Ctx) -> Response {
    not_allowed()
}

#[delete("/mcp")]
async fn end(_ctx: Ctx) -> Response {
    not_allowed()
}

fn not_allowed() -> Response {
    Response::empty(StatusCode::METHOD_NOT_ALLOWED).header(header::ALLOW, HeaderValue::from_static("POST"))
}
