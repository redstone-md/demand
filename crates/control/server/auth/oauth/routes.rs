//! `/auth/<provider>` starts a sign-in, `/auth/<provider>/callback` finishes it.

use serde::{Deserialize, Serialize};
use voltrs::prelude::*;
use voltrs::serde_json;

use crate::access::Access;
use crate::app::{ResultExt, Services, localized, plain_locale};
use crate::auth::Auth;
use crate::auth::application::Newcomer;
use crate::auth::domain::User;
use crate::auth::presentation::SessionCookie;
use crate::auth::presentation::guards::resolve;
use crate::setup::Setup;
use crate::setup::presentation::SetupCookie;

const PENDING_COOKIE: &str = "oauth_pending";

/// The authorization in progress; the encrypted cookie binds the callback to the browser that started it.
#[derive(Serialize, Deserialize)]
struct Pending {
    provider: String,
    state: String,
    verifier: String,
    next: String,
    /// Linking a provider to the signed-in account from the settings page.
    link: bool,
    /// The token of the invite link the sign-in started from: it allows a new account and is accepted after.
    #[serde(default)]
    invite: Option<String>,
    /// The setup code the sign-in started with: it allows the first account.
    #[serde(default)]
    setup: Option<String>,
    /// The page's locale, so the callback opens the next page in the same language; empty for the default.
    #[serde(default)]
    locale: String,
}

/// `?next=/path` opens that page after signing in; `?link=1` adds the provider to the current account;
/// `?setup=1` makes the first account with the setup code this browser holds;
/// `?invite=<token>` signs up or in through an invite link and accepts it; `?locale=` keeps the page's language.
#[get("/auth/[provider]")]
async fn start(ctx: Ctx) -> Result<Response> {
    let auth = ctx.state::<Auth>();
    let provider = auth.providers.find(ctx.param("provider").unwrap_or_default()).ok_or_else(not_found)?;
    let authorization = auth.providers.authorize(provider)?;
    let next = ctx.query_param("next");
    let pending = Pending {
        provider: provider.id().into(),
        state: authorization.state,
        verifier: authorization.verifier,
        next: crate::auth::presentation::local_path(next.as_deref(), "/dashboard"),
        link: ctx.query_param("link").is_some(),
        invite: ctx.query_param("invite").filter(|token| !token.is_empty()),
        setup: ctx.query_param("setup").and_then(|_| SetupCookie::read(&ctx)),
        locale: plain_locale(ctx.query_param("locale").as_deref()),
    };
    let value = serde_json::to_string(&pending).or_internal("cannot encode the OAuth state")?;
    // Lax, not Strict: the provider sends the browser back with a cross-site top-level GET.
    let cookie = Cookie::new(PENDING_COOKIE, value)
        .max_age(600)
        .secure(ctx.state::<Services>().config.secure_cookies())
        .same_site(SameSite::Lax);
    ctx.set_private_cookie(cookie)?;
    Ok(Response::redirect(StatusCode::FOUND, &authorization.url))
}

#[get("/auth/[provider]/callback")]
async fn callback(ctx: Ctx) -> Result<Response> {
    let pending = ctx.private_cookie(PENDING_COOKIE).and_then(|value| serde_json::from_str::<Pending>(&value).ok());
    ctx.remove_cookie(PENDING_COOKIE);
    let failure_page = match &pending {
        Some(pending) if pending.link => "/settings",
        Some(pending) if pending.setup.is_some() => "/setup",
        _ => "/sign-in",
    };
    let locale = pending.as_ref().map(|p| p.locale.clone()).unwrap_or_default();
    let failure_page = localized(&locale, failure_page);
    let location = match finish(&ctx, pending).await {
        Ok(location) => localized(&locale, &location),
        Err(error) => {
            let message: String = url::form_urlencoded::byte_serialize(error.message().as_bytes()).collect();
            format!("{failure_page}?error={message}")
        }
    };
    Ok(Response::redirect(StatusCode::FOUND, &location))
}

async fn finish(ctx: &Ctx, pending: Option<Pending>) -> Result<String> {
    let expired = || Error::bad_request("The sign-in took too long or was started elsewhere. Try again.");
    let pending = pending.ok_or_else(expired)?;
    let provider_id = ctx.param("provider").unwrap_or_default();
    if pending.provider != provider_id || ctx.query_param("state").as_deref() != Some(pending.state.as_str()) {
        return Err(expired());
    }
    if ctx.query_param("error").is_some() {
        return Err(Error::bad_request("The sign-in was cancelled."));
    }
    let code = ctx.query_param("code").ok_or_else(expired)?;
    let auth = ctx.state::<Auth>();
    let provider = auth.providers.find(provider_id).ok_or_else(not_found)?;
    let profile = auth.providers.complete(provider, code, pending.verifier).await?;
    if pending.link {
        let (_, current) = resolve(ctx).await?.ok_or_else(|| Error::unauthorized("sign in to link an account"))?;
        auth.linker.sign_in(profile, Some(current), Newcomer::Refused).await?;
        ctx.revalidate_path("/settings");
        return Ok("/settings".into());
    }
    if let Some(code) = &pending.setup {
        let create = |founder| auth.linker.sign_in(profile, None, Newcomer::Founder(founder));
        let user = ctx.state::<Setup>().service.found(code, create).await?;
        SetupCookie::clear(ctx);
        return signed_in(ctx, &user, pending.next).await;
    }
    let access = &ctx.state::<Access>().service;
    // An invite opens registration only for the address it was sent to.
    let email = profile.email.as_deref().filter(|_| profile.email_verified).unwrap_or_default();
    let invited = match &pending.invite {
        Some(token) => access.preview(token).await?.is_some_and(|(invite, _)| invite.is_for(email)),
        None => false,
    };
    let welcome = invited || auth.accounts.may_register().await?;
    let newcomer = if welcome { Newcomer::Member } else { Newcomer::Refused };
    let user = auth.linker.sign_in(profile, None, newcomer).await?;
    if let Some(token) = pending.invite.as_deref().filter(|_| invited) {
        // The sign-in stands even if the grant does not, such as an owner opening their own invite.
        if let Err(error) = access.accept(token, &user).await {
            voltrs::log::warn(&format!("invite not accepted by {}: {}", user.id, error.message()));
        }
    }
    signed_in(ctx, &user, pending.next).await
}

/// Starts the session of `user` and leads to `next`.
async fn signed_in(ctx: &Ctx, user: &User, next: String) -> Result<String> {
    let secret = ctx.state::<Auth>().sessions.start(user, ctx.header("user-agent").unwrap_or("unknown")).await?;
    SessionCookie::set(ctx, secret)?;
    Ok(next)
}
