//! Loaders of the sign-in pages.

use voltrs::prelude::*;

use super::actions::start_session;
use super::guards::resolve;
use crate::app::page_query;
use crate::auth::Auth;
use crate::auth::oauth::ProviderInfo;

/// The sign-in and sign-up pages: the configured OAuth providers and an error from a failed OAuth round trip.
#[model]
struct AuthPage {
    providers: Vec<ProviderInfo>,
    error: Option<String>,
    /// Whether someone without an invite may sign up: the instance is open, or has no account yet.
    may_register: bool,
}

/// A page opened from an emailed link; the loader keeps it from being prerendered without its token.
#[model]
struct TokenPage {
    token: String,
}

#[model]
struct VerifyEmail {
    token: String,
}

#[loader("/verify-email")]
async fn verify_email_page(ctx: Ctx) -> Result<TokenPage> {
    Ok(TokenPage { token: page_query(&ctx, "token").unwrap_or_default() })
}

#[loader("/reset-password")]
async fn reset_password_page(ctx: Ctx) -> Result<TokenPage> {
    Ok(TokenPage { token: page_query(&ctx, "token").unwrap_or_default() })
}

#[loader("/sign-in")]
async fn sign_in_page(ctx: Ctx) -> Result<AuthPage> {
    auth_page(&ctx).await
}

#[loader("/sign-up")]
async fn sign_up_page(ctx: Ctx) -> Result<AuthPage> {
    auth_page(&ctx).await
}

/// Signed-in visitors skip the forms.
async fn auth_page(ctx: &Ctx) -> Result<AuthPage> {
    if resolve(ctx).await?.is_some() {
        return Err(redirect("/dashboard"));
    }
    let auth = ctx.state::<Auth>();
    Ok(AuthPage {
        providers: auth.providers.list(),
        error: page_query(ctx, "error"),
        may_register: auth.accounts.may_register().await?,
    })
}

/// Email links only open a page with a button: mail scanners that follow links do not use up the token.
#[action]
async fn verify_email(ctx: Ctx, input: VerifyEmail) -> Result<()> {
    let user = ctx.state::<Auth>().recovery.verify_email(&input.token).await?;
    match resolve(&ctx).await? {
        Some(_) => Err(redirect("/dashboard")),
        None => start_session(&ctx, &user, Some("/dashboard")).await,
    }
}
