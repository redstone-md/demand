//! API tokens on the settings page. Only a browser session makes or revokes them, so a token cannot mint more.

use voltrs::prelude::*;

use super::guards::{browser_session, current_user};
use crate::auth::Auth;
use crate::auth::domain::ApiToken;

#[model]
pub struct CreateApiToken {
    pub name: String,
}

/// A new token with its secret, shown once.
#[model]
pub struct IssuedApiToken {
    pub token: ApiToken,
    /// Send it as `Authorization: Bearer <secret>`.
    pub secret: String,
}

#[model]
pub struct RevokeApiToken {
    pub id: String,
}

#[action(guard = browser_session)]
async fn create_api_token(ctx: Ctx, input: CreateApiToken) -> Result<IssuedApiToken> {
    let user = current_user(&ctx)?;
    let (token, secret) = ctx.state::<Auth>().api_tokens.create(&user, &input.name).await?;
    ctx.revalidate_path("/settings");
    Ok(IssuedApiToken { token, secret })
}

#[action(guard = browser_session)]
async fn revoke_api_token(ctx: Ctx, input: RevokeApiToken) -> Result<()> {
    let user = current_user(&ctx)?;
    ctx.state::<Auth>().api_tokens.revoke(&user, &input.id).await?;
    ctx.revalidate_path("/settings");
    Ok(())
}
