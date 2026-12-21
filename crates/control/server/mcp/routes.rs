//! `/mcp`: requests are POSTed and answered with JSON. This server opens no event stream and keeps no
//! session, so GET and DELETE are refused, as the Streamable HTTP transport allows.

use voltrs::http::{HeaderValue, header};
use voltrs::prelude::*;

use super::catalogue::Catalogue;
use super::protocol::answer;
use crate::auth::presentation::guards::signed_in;

#[post("/mcp")]
async fn call(ctx: Ctx) -> Response {
    // The guard runs here rather than in the attribute, so a refusal can tell the client to send a token.
    if let Err(error) = signed_in(&ctx).await {
        let refused = Response::json(&json!({ "error": error.message() })).status(error.status());
        return match error.status() {
            StatusCode::UNAUTHORIZED => {
                refused.header(header::WWW_AUTHENTICATE, HeaderValue::from_static("Bearer realm=\"demand\""))
            }
            _ => refused,
        };
    }
    match answer(ctx.body(), &Catalogue { ctx: &ctx }).await {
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
