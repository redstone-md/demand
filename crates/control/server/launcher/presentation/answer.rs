//! Answers in the launcher's own form.

use voltrs::http::HeaderMap;
use voltrs::prelude::*;

use crate::launcher::Launcher;
use crate::launcher::application::LauncherService;
use crate::launcher::domain::{Player, TokenKind};

pub fn service(ctx: &Ctx) -> &std::sync::Arc<LauncherService> {
    &ctx.state::<Launcher>().service
}

/// The answer, or the error as `{code, message}`.
pub fn answered(result: Result<Response>) -> Response {
    result.unwrap_or_else(|error| {
        let code = match error.status() {
            StatusCode::NOT_FOUND => "not_found",
            StatusCode::BAD_REQUEST | StatusCode::UNPROCESSABLE_ENTITY => "invalid",
            StatusCode::CONFLICT => "conflict",
            StatusCode::UNAUTHORIZED => "unauthorized",
            StatusCode::FORBIDDEN => "forbidden",
            StatusCode::TOO_MANY_REQUESTS => "rate_limited",
            StatusCode::BAD_GATEWAY | StatusCode::SERVICE_UNAVAILABLE => "upstream",
            _ => "internal",
        };
        if error.status().is_server_error() {
            voltrs::log::error(&format!("the launcher's request failed: {error}"));
        }
        // The launcher shows one line, so it gets what is wrong with the first field.
        let field = error.field_errors().and_then(|fields| fields.values().flatten().next());
        let message = match field {
            Some(field) => field.as_str(),
            None if code == "internal" => "Something went wrong.",
            None => error.message(),
        };
        Response::json(&json!({ "code": code, "message": message })).status(error.status())
    })
}

/// The token of `Authorization: Bearer`.
pub fn bearer(headers: &HeaderMap) -> Option<&str> {
    headers.get("authorization")?.to_str().ok()?.strip_prefix("Bearer ").map(str::trim)
}

/// The player whose launcher asks.
pub async fn player(ctx: &Ctx) -> Result<Player> {
    let signed_out = || Error::new(StatusCode::UNAUTHORIZED, "Sign in again.").public();
    let token = bearer(ctx.headers()).ok_or_else(signed_out)?;
    let found = service(ctx).signed_in(token, TokenKind::Launcher).await?;
    found.map(|(player, _)| player).ok_or_else(signed_out)
}

pub fn empty() -> Response {
    Response::empty(StatusCode::NO_CONTENT)
}
