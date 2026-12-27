//! The page an invite link opens: sign up with the invited address, or sign in, then accept.

use voltrs::prelude::*;

use super::views::RightsView;
use crate::access::Access;
use crate::app::page_query;
use crate::auth::Auth;
use crate::auth::domain::User;
use crate::auth::oauth::ProviderInfo;
use crate::auth::presentation::guards::{current_user, resolve, signed_in};
use crate::auth::presentation::limits::RateLimit;
use crate::auth::presentation::start_session;

/// Where an accepted invite leads: a short welcome the first time, then the servers now shared with the member.
const AFTER: &str = "/welcome";

#[model]
pub struct InviteSummary {
    pub owner_name: String,
    /// The invited address; masked when another account is signed in.
    pub email: String,
    /// Whether the signed-in account is not the invited one, which cannot accept it.
    pub wrong_account: bool,
    pub rights: RightsView,
    pub expires_at: i64,
}

#[model]
struct InvitePage {
    token: String,
    /// `None` when the link is invalid, used, revoked or expired.
    invite: Option<InviteSummary>,
    /// The signed-in account, which accepting attaches the grant to.
    viewer: Option<User>,
    /// Whether the invited address already has an account, which signs in instead of signing up.
    account_exists: bool,
    providers: Vec<ProviderInfo>,
}

#[model]
pub struct AcceptInvite {
    pub token: String,
}

#[model]
pub struct RegisterWithInvite {
    pub token: String,
    pub name: String,
    pub password: String,
}

#[loader("/invite")]
async fn invite_page(ctx: Ctx) -> Result<InvitePage> {
    let token = page_query(&ctx, "token").unwrap_or_default();
    let viewer = resolve(&ctx).await?.map(|(_, user)| user);
    let auth = ctx.state::<Auth>();
    let (invite, account_exists) = match ctx.state::<Access>().service.preview(&token).await? {
        Some((invite, owner)) => {
            let exists = auth.accounts.by_email(&invite.email).await?.is_some();
            let wrong_account = viewer.as_ref().is_some_and(|viewer| !invite.is_for(&viewer.email));
            let summary = InviteSummary {
                owner_name: owner.name,
                email: if wrong_account { invite.masked_email() } else { invite.email.clone() },
                wrong_account,
                rights: invite.rights.into(),
                expires_at: invite.expires_at,
            };
            (Some(summary), exists)
        }
        None => (None, false),
    };
    Ok(InvitePage { token, invite, viewer, account_exists, providers: auth.providers.list() })
}

/// Attaches the grant to the signed-in account.
#[action(guard = signed_in)]
async fn accept_invite(ctx: Ctx, input: AcceptInvite) -> Result<()> {
    ctx.state::<Access>().service.accept(&input.token, &current_user(&ctx)?).await?;
    Err(redirect(AFTER))
}

/// Creates the account of the invited address, attaches the grant and signs in.
#[action]
async fn register_with_invite(ctx: Ctx, input: RegisterWithInvite) -> Result<()> {
    RateLimit::SIGN_UP.check(&ctx).await?;
    let user = ctx.state::<Access>().service.register(&input.token, &input.name, input.password).await?;
    start_session(&ctx, &user, Some(AFTER)).await
}
