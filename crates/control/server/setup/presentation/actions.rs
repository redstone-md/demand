//! Actions of the wizard. Its steps save through the actions of their own modules; these only move it along.

use voltrs::prelude::*;

use super::cookie::SetupCookie;
use super::views::{FirstServerForm, first_server_form, protect};
use crate::auth::Auth;
use crate::auth::presentation::guards::{current_actor, current_user, signed_in};
use crate::auth::presentation::limits::RateLimit;
use crate::auth::presentation::{local_path, start_session};
use crate::setup::Setup;
use crate::setup::application::WRONG_CODE;
use crate::setup::domain::{Mark, SetupStep};

#[model]
pub struct EnterSetupCode {
    pub code: String,
}

#[model]
pub struct FoundInstance {
    pub name: String,
    pub email: String,
    pub password: String,
}

#[model]
pub struct GoToSetupStep {
    pub step: SetupStep,
}

#[model]
pub struct FinishSetup {
    pub next: Option<String>,
}

#[model]
pub struct FirstServerGame {
    pub egg: String,
}

#[model]
pub struct MarkSeen {
    pub mark: Mark,
}

/// Takes a code typed by hand; the browser then keeps it as if it came with the link.
#[action]
async fn enter_setup_code(ctx: Ctx, input: EnterSetupCode) -> Result<()> {
    RateLimit::SETUP.check(&ctx).await?;
    if !ctx.state::<Setup>().service.accepts(&input.code).await? {
        return Err(Error::validation([("code", WRONG_CODE)]));
    }
    SetupCookie::set(&ctx, input.code)?;
    Err(redirect("/setup"))
}

/// Makes the first account with the code this browser holds, and signs it in.
#[action]
async fn found_instance(ctx: Ctx, input: FoundInstance) -> Result<()> {
    RateLimit::SETUP.check(&ctx).await?;
    let code = SetupCookie::read(&ctx).ok_or_else(|| Error::forbidden(WRONG_CODE))?;
    let accounts = &ctx.state::<Auth>().accounts;
    let create = |founder| accounts.register_founder(founder, &input.name, &input.email, input.password);
    let user = ctx.state::<Setup>().service.found(&code, create).await?;
    SetupCookie::clear(&ctx);
    start_session(&ctx, &user, Some("/setup")).await
}

#[action(guard = signed_in)]
async fn go_to_setup_step(ctx: Ctx, input: GoToSetupStep) -> Result<()> {
    if input.step == SetupStep::Done {
        protect(&ctx).await?;
    }
    ctx.state::<Setup>().service.go_to(&current_user(&ctx)?.id, input.step).await
}

/// Ends the wizard and opens `next`, or the overview.
#[action(guard = signed_in)]
async fn finish_setup(ctx: Ctx, input: FinishSetup) -> Result<()> {
    ctx.state::<Setup>().service.finish(&current_user(&ctx)?.id).await?;
    Err(redirect(local_path(input.next.as_deref(), "/dashboard")))
}

/// What the wizard asks about a game before it creates the first server.
#[action(guard = signed_in)]
async fn first_server_options(ctx: Ctx, input: FirstServerGame) -> Result<FirstServerForm> {
    first_server_form(&ctx, &current_actor(&ctx)?, &input.egg).await
}

/// Remembers that the signed-in person has seen something, so it is not shown again.
#[action(guard = signed_in)]
async fn mark_seen(ctx: Ctx, input: MarkSeen) -> Result<()> {
    ctx.state::<Setup>().service.mark_seen(&current_user(&ctx)?.id, input.mark).await?;
    ctx.revalidate_path("/dashboard");
    Ok(())
}
