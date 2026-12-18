//! `/storage/oauth/<drive>` starts connecting a drive, `/storage/oauth/<drive>/callback` finishes it.

use serde::{Deserialize, Serialize};
use voltrs::prelude::*;
use voltrs::serde_json;

use crate::app::ResultExt;
use crate::auth::presentation::guards::{current_user, signed_in};
use crate::storage::Storage;

const PENDING_COOKIE: &str = "storage_oauth_pending";

/// The connection in progress, in an encrypted cookie: it binds the callback to the browser and the account
/// that started it, and carries the PKCE verifier.
#[derive(Serialize, Deserialize)]
struct Pending {
    drive: String,
    state: String,
    verifier: String,
    user_id: String,
    name: String,
}

/// `?name=` names the new target; the provider's own name is used when it is empty.
#[get("/storage/oauth/[drive]", guard = signed_in)]
async fn connect(ctx: Ctx) -> Result<Response> {
    let storage = ctx.state::<Storage>().service()?;
    let kind = storage.drive_kind(ctx.param("drive").unwrap_or_default()).ok_or_else(Error::not_found)?;
    let authorization = storage.authorize_drive(kind)?;
    let pending = Pending {
        drive: kind.as_str().to_owned(),
        state: authorization.state,
        verifier: authorization.verifier,
        user_id: current_user(&ctx)?.id,
        name: ctx.query_param("name").unwrap_or_default().chars().take(120).collect(),
    };
    let value = serde_json::to_string(&pending).or_internal("cannot encode the OAuth state")?;
    // Lax, not Strict: the provider sends the browser back with a cross-site top-level GET.
    let cookie =
        Cookie::new(PENDING_COOKIE, value).max_age(600).secure(!cfg!(debug_assertions)).same_site(SameSite::Lax);
    ctx.set_private_cookie(cookie)?;
    Ok(Response::redirect(StatusCode::FOUND, &authorization.url))
}

#[get("/storage/oauth/[drive]/callback", guard = signed_in)]
async fn callback(ctx: Ctx) -> Result<Response> {
    let pending = ctx.private_cookie(PENDING_COOKIE).and_then(|value| serde_json::from_str::<Pending>(&value).ok());
    ctx.remove_cookie(PENDING_COOKIE);
    let location = match finish(&ctx, pending).await {
        Ok(name) => format!("/storage?connected={}", encode(&name)),
        Err(error) => format!("/storage?error={}", encode(error.message())),
    };
    Ok(Response::redirect(StatusCode::FOUND, &location))
}

/// Checks the state against the cookie and the signed-in account, then stores the drive; returns its name.
async fn finish(ctx: &Ctx, pending: Option<Pending>) -> Result<String> {
    let expired = || Error::bad_request("The connection took too long or was started elsewhere. Try again.");
    let pending = pending.ok_or_else(expired)?;
    let owner = current_user(ctx)?;
    let state_matches = ctx.query_param("state").as_deref() == Some(pending.state.as_str());
    if pending.drive != ctx.param("drive").unwrap_or_default() || pending.user_id != owner.id || !state_matches {
        return Err(expired());
    }
    if ctx.query_param("error").is_some() {
        return Err(Error::bad_request("The connection was cancelled."));
    }
    let code = ctx.query_param("code").ok_or_else(expired)?;
    let storage = ctx.state::<Storage>().service()?;
    let kind = storage.drive_kind(&pending.drive).ok_or_else(Error::not_found)?;
    let target = storage.connect_drive(&owner, kind, &pending.name, code, pending.verifier).await?;
    ctx.revalidate_path("/storage");
    Ok(target.name)
}

fn encode(text: &str) -> String {
    url::form_urlencoded::byte_serialize(text.as_bytes()).collect()
}
