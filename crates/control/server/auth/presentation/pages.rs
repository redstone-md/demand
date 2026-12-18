//! Loaders of the sign-in pages and the dashboard.

use voltrs::prelude::*;

use super::actions::start_session;
use super::guards::{current_user, resolve, signed_in};
use crate::auth::Auth;
use crate::auth::domain::User;
use crate::auth::oauth::ProviderInfo;

/// The sign-in and sign-up pages: the configured OAuth providers and an error from a failed OAuth round trip.
#[model]
struct AuthPage {
    providers: Vec<ProviderInfo>,
    error: Option<String>,
    /// Whether someone without an invite may sign up: the instance is open, or has no account yet.
    may_register: bool,
}

#[model]
struct DashboardPage {
    viewer: User,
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
    Ok(TokenPage { token: ctx.query_param("token").unwrap_or_default() })
}

#[loader("/reset-password")]
async fn reset_password_page(ctx: Ctx) -> Result<TokenPage> {
    Ok(TokenPage { token: ctx.query_param("token").unwrap_or_default() })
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
        error: ctx.query_param("error"),
        may_register: auth.accounts.may_register().await?,
    })
}

#[loader("/dashboard", guard = signed_in)]
async fn dashboard(ctx: Ctx) -> Result<DashboardPage> {
    Ok(DashboardPage { viewer: current_user(&ctx)? })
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
