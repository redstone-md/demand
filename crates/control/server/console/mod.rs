//! Signed-in pages of the domains that have no module yet: servers, libraries, machines and storage.
//!
//! Each loader only hands the viewer to the app shell. When a domain module lands, it moves its
//! loader into its own `presentation` layer and returns the domain's data.

use voltrs::prelude::*;

use crate::auth::domain::User;
use crate::auth::presentation::guards::{current_user, signed_in};

#[model]
struct ConsolePage {
    viewer: User,
}

fn page(ctx: &Ctx) -> Result<ConsolePage> {
    Ok(ConsolePage { viewer: current_user(ctx)? })
}

#[loader("/servers", guard = signed_in)]
async fn servers(ctx: Ctx) -> Result<ConsolePage> {
    page(&ctx)
}

#[loader("/libraries", guard = signed_in)]
async fn libraries(ctx: Ctx) -> Result<ConsolePage> {
    page(&ctx)
}

#[loader("/machines", guard = signed_in)]
async fn machines(ctx: Ctx) -> Result<ConsolePage> {
    page(&ctx)
}

#[loader("/storage", guard = signed_in)]
async fn storage(ctx: Ctx) -> Result<ConsolePage> {
    page(&ctx)
}
