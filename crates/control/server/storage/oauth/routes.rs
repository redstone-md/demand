//! `/storage/oauth/<drive>` starts connecting a drive, `/storage/oauth/<drive>/callback` finishes it. With a
//! built-in desktop client the provider redirects to a loopback address instead, and the owner pastes that
//! address into the Storage page (see `paste`).

use serde::{Deserialize, Serialize};
use voltrs::prelude::*;
use voltrs::serde_json;

use super::paste::{Consent, Problem};

use crate::access::domain::Capability;
use crate::access::presentation::owners::owner_for;
use crate::app::ResultExt;
use crate::auth::presentation::guards::{current_actor, current_user, signed_in};
use crate::storage::Storage;

const PENDING_COOKIE: &str = "storage_oauth_pending";
const STORAGE: Capability = Capability::StorageManage;
/// Seconds a connection may take; long enough to copy and paste the loopback address back.
const PENDING_TTL: i64 = 30 * 60;

/// The connection in progress, in an encrypted cookie: it binds the callback to the browser and the account
/// that started it, and carries the PKCE verifier.
#[derive(Serialize, Deserialize)]
pub(super) struct Pending {
    drive: String,
    state: String,
    verifier: String,
    user_id: String,
    /// The account the drive goes to: the user's own, or one that lets them manage its storage.
    #[serde(default)]
    owner_id: String,
    name: String,
    /// The page's locale, to come back to the same language; empty for the default.
    #[serde(default)]
    locale: String,
}

/// `?owner=` adds the drive to an account that lets the viewer manage its storage. `?name=` names the new target; the provider's own name is used when it is empty. `?locale=` is the page's
/// locale, so the callback returns to the Storage page in the same language.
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
        owner_id: owner_for(&ctx, &current_actor(&ctx)?, ctx.query_param("owner").as_deref(), STORAGE).await?.id,
        name: ctx.query_param("name").unwrap_or_default().chars().take(120).collect(),
        locale: locale(ctx.query_param("locale").as_deref()),
    };
    let value = serde_json::to_string(&pending).or_internal("cannot encode the OAuth state")?;
    // Lax, not Strict: the provider sends the browser back with a cross-site top-level GET.
    let cookie = Cookie::new(PENDING_COOKIE, value)
        .max_age(PENDING_TTL)
        .secure(!cfg!(debug_assertions))
        .same_site(SameSite::Lax);
    ctx.set_private_cookie(cookie)?;
    Ok(Response::redirect(StatusCode::FOUND, &authorization.url))
}

#[get("/storage/oauth/[drive]/callback", guard = signed_in)]
async fn callback(ctx: Ctx) -> Result<Response> {
    let pending = pending(&ctx);
    ctx.remove_cookie(PENDING_COOKIE);
    let page = storage_page(pending.as_ref().map_or("", |pending| pending.locale.as_str()));
    let consent = Consent::from_query(&ctx);
    let location = match finish(&ctx, pending, ctx.param("drive").unwrap_or_default(), None, consent).await {
        Ok(name) => format!("{page}?connected={}", encode(&name)),
        Err(problem) => format!("{page}?error={}", encode(&problem.message())),
    };
    Ok(Response::redirect(StatusCode::FOUND, &location))
}

/// The connection in progress in this browser, if its cookie is still there.
pub(super) fn pending(ctx: &Ctx) -> Option<Pending> {
    ctx.private_cookie(PENDING_COOKIE).and_then(|value| serde_json::from_str::<Pending>(&value).ok())
}

/// Ends the connection in progress in this browser.
pub(super) fn forget(ctx: &Ctx) {
    ctx.remove_cookie(PENDING_COOKIE);
}

/// Checks the provider's answer against the cookie and the signed-in account, then stores the drive; returns
/// its name.
pub(super) async fn finish(
    ctx: &Ctx,
    pending: Option<Pending>,
    drive: &str,
    owner: Option<&str>,
    consent: Consent,
) -> std::result::Result<String, Problem> {
    let pending = pending.filter(|pending| pending.drive == drive).ok_or(Problem::Expired)?;
    // A paste form names the account it was opened for; a later Connect for another account replaced the cookie.
    if owner.is_some_and(|owner| owner != pending.owner_id) {
        return Err(Problem::Mismatch);
    }
    let actor = current_actor(ctx).map_err(Problem::Other)?;
    if pending.user_id != actor.id() {
        return Err(Problem::OtherAccount);
    }
    // A bare code carries no state; the cookie and the PKCE verifier still tie it to this browser's attempt.
    // Checked before a cancellation, so an answer from another attempt cannot clear this one.
    if !consent.bare && consent.state.as_deref() != Some(pending.state.as_str()) {
        return Err(Problem::Mismatch);
    }
    if consent.error.is_some() {
        return Err(Problem::Cancelled);
    }
    let code = consent.code.ok_or(Problem::Malformed)?;
    let connect = async {
        let storage = ctx.state::<Storage>().service()?;
        let kind = storage.drive_kind(&pending.drive).ok_or_else(Error::not_found)?;
        // Checked again: access to the owner may have been taken away during the round trip.
        let owner = owner_for(ctx, &actor, Some(&pending.owner_id), STORAGE).await?;
        storage.connect_drive(&owner, kind, &pending.name, code, pending.verifier).await
    };
    let target = connect.await.map_err(Problem::Other)?;
    ctx.revalidate_path("/storage");
    Ok(target.name)
}

/// A locale code such as `ru` or `pt-br`, or empty. Anything else is dropped, so the return path built from it
/// stays a relative path on this site.
fn locale(text: Option<&str>) -> String {
    let text = text.unwrap_or_default();
    let valid = (2..=10).contains(&text.len()) && text.bytes().all(|byte| byte.is_ascii_lowercase() || byte == b'-');
    if valid { text.to_owned() } else { String::new() }
}

fn storage_page(locale: &str) -> String {
    if locale.is_empty() { "/storage".to_owned() } else { format!("/{locale}/storage") }
}

fn encode(text: &str) -> String {
    url::form_urlencoded::byte_serialize(text.as_bytes()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_plain_locale_shapes_the_return_path() {
        assert_eq!(storage_page(&locale(Some("ru"))), "/ru/storage");
        assert_eq!(storage_page(&locale(None)), "/storage");
        for hostile in ["/evil.example", "ru/../x", "//evil", "RU", "ru?x=1"] {
            assert_eq!(storage_page(&locale(Some(hostile))), "/storage", "{hostile}");
        }
    }
}
