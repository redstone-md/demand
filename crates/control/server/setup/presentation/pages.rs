//! The setup page: what it shows depends on how far the instance is.

use voltrs::prelude::*;

use super::cookie::SetupCookie;
use super::views::{WizardView, wizard};
use crate::access::Access;
use crate::app::page_query;
use crate::auth::Auth;
use crate::auth::oauth::ProviderInfo;
use crate::auth::presentation::guards::resolve;
use crate::auth::presentation::limits::RateLimit;
use crate::setup::Setup;

#[model]
#[serde(rename_all = "lowercase")]
enum SetupStage {
    /// Nobody has an account, and this browser has no setup code.
    Locked,
    /// This browser may make the first account.
    Account,
    /// The first account is there and goes through the steps.
    Wizard,
}

#[model]
struct SetupPage {
    stage: SetupStage,
    providers: Vec<ProviderInfo>,
    /// The link carried a code that does not match.
    wrong_code: bool,
    /// What went wrong on the way back from an OAuth provider or a drive.
    error: Option<String>,
    wizard: Option<WizardView>,
}

#[loader("/setup")]
async fn setup_page(ctx: Ctx) -> Result<SetupPage> {
    let service = &ctx.state::<Setup>().service;
    let mut page = SetupPage {
        stage: SetupStage::Locked,
        providers: ctx.state::<Auth>().providers.list(),
        wrong_code: false,
        error: page_query(&ctx, "error"),
        wizard: None,
    };
    if service.waits().await? {
        let given = page_query(&ctx, "code").filter(|code| !code.is_empty());
        if let Some(code) = &given {
            RateLimit::SETUP.check(&ctx).await?;
            if service.accepts(code).await? {
                SetupCookie::set(&ctx, code.clone())?;
                page.stage = SetupStage::Account;
                return Ok(page);
            }
        }
        page.wrong_code = given.is_some();
        if let Some(kept) = SetupCookie::read(&ctx).filter(|_| !page.wrong_code)
            && service.accepts(&kept).await?
        {
            page.stage = SetupStage::Account;
        }
        return Ok(page);
    }
    let Some((_, user)) = resolve(&ctx).await? else { return Err(redirect("/sign-in")) };
    let Some(step) = service.progress(&user.id).await? else { return Err(redirect("/dashboard")) };
    let actor = ctx.state::<Access>().service.actor(user).await?;
    page.wizard = Some(wizard(&ctx, actor, step).await?);
    page.stage = SetupStage::Wizard;
    Ok(page)
}
