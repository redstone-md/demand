//! Sign-up, sign-in, sign-out and the email links.

use voltrs::prelude::*;

use super::cookie::{SessionCookie, local_path};
use super::guards::{current_session, current_user, signed_in};
use super::limits::RateLimit;
use crate::app::Notice;
use crate::auth::Auth;
use crate::auth::domain::User;
use crate::mail::Lang;

#[model]
pub struct SignUp {
    pub name: String,
    pub email: String,
    pub password: String,
    /// Local path to open after signing in.
    pub next: Option<String>,
}

#[model]
pub struct SignIn {
    pub email: String,
    pub password: String,
    pub next: Option<String>,
}

#[model]
pub struct ForgotPassword {
    pub email: String,
}

#[model]
pub struct ResetPassword {
    pub token: String,
    pub password: String,
}

#[action]
async fn sign_up(ctx: Ctx, input: SignUp) -> Result<()> {
    RateLimit::SIGN_UP.check(&ctx).await?;
    let user = ctx
        .state::<Auth>()
        .accounts
        .register(&input.name, &input.email, input.password, Lang::from_locale(ctx.locale()))
        .await?;
    start_session(&ctx, &user, input.next.as_deref()).await
}

#[action]
async fn sign_in(ctx: Ctx, input: SignIn) -> Result<()> {
    RateLimit::SIGN_IN.check(&ctx).await?;
    let user = ctx.state::<Auth>().accounts.authenticate(&input.email, input.password).await?;
    let user = user.ok_or_else(|| Error::validation([("password", "Wrong email or password")]))?;
    start_session(&ctx, &user, input.next.as_deref()).await
}

#[model]
pub struct SignOut {
    /// Local path to open after signing out, such as an invite meant for another account.
    pub next: Option<String>,
}

#[action(guard = signed_in)]
async fn sign_out(ctx: Ctx, input: SignOut) -> Result<()> {
    let (user, session) = (current_user(&ctx)?, current_session(&ctx)?);
    ctx.state::<Auth>().sessions.revoke(&user, &session.id).await?;
    SessionCookie::clear(&ctx);
    Err(redirect(local_path(input.next.as_deref(), "/")))
}

#[action]
async fn forgot_password(ctx: Ctx, input: ForgotPassword) -> Result<Notice> {
    RateLimit::EMAIL.check(&ctx).await?;
    ctx.state::<Auth>().recovery.request_reset(&input.email, Lang::from_locale(ctx.locale())).await?;
    Ok(Notice { message: "If an account uses this address, a reset link is on its way.".into() })
}

#[action]
async fn reset_password(ctx: Ctx, input: ResetPassword) -> Result<()> {
    RateLimit::EMAIL.check(&ctx).await?;
    let user = ctx.state::<Auth>().recovery.reset_password(&input.token, input.password).await?;
    start_session(&ctx, &user, Some("/dashboard")).await
}

#[action(guard = signed_in)]
async fn resend_verification(ctx: Ctx) -> Result<Notice> {
    RateLimit::EMAIL.check(&ctx).await?;
    let user = current_user(&ctx)?;
    if user.email_verified {
        return Ok(Notice { message: "Your email is already confirmed.".into() });
    }
    ctx.state::<Auth>().recovery.send_verification(&user, Lang::from_locale(ctx.locale())).await?;
    Ok(Notice { message: format!("We sent a new link to {}.", user.email) })
}

/// Sets the session cookie and redirects, the way Next.js `redirect()` ends an action.
pub async fn start_session(ctx: &Ctx, user: &User, next: Option<&str>) -> Result<()> {
    let secret = ctx.state::<Auth>().sessions.start(user, ctx.header("user-agent").unwrap_or("unknown")).await?;
    SessionCookie::set(ctx, secret)?;
    Err(redirect(local_path(next, "/dashboard")))
}
