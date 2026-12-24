//! `/play/<code>`: the one link an invited player needs. Open to anyone who has the code.

use voltrs::prelude::*;

use super::answer::service;
use super::studio::listed;
use super::views::address;
use crate::auth::presentation::limits::RateLimit;

/// Codes are not found by trying.
const OPEN: RateLimit = RateLimit::new("launcher-play", 60, 600);

#[model]
struct PlayPage {
    /// The launcher's title.
    title: String,
    /// `None` when the code is wrong, used up or expired.
    invite: Option<PlayInvite>,
}

#[model]
struct PlayInvite {
    /// What the player enters in the launcher.
    address: String,
    code: String,
    /// The one name it is for.
    name: Option<String>,
    /// Names of the servers they can play on.
    servers: Vec<String>,
}

#[loader("/play/[code]")]
async fn play(ctx: Ctx) -> Result<PlayPage> {
    OPEN.check(&ctx).await?;
    let service = service(&ctx);
    let invite = match service.open_invite(ctx.param("code").unwrap_or_default()).await? {
        Some(invite) => {
            let servers = listed(&ctx).await?.into_iter().map(|server| server.name).collect();
            let (address, _) = address(service.address());
            Some(PlayInvite { address, code: invite.code, name: invite.name, servers })
        }
        None => None,
    };
    // Without a code the page says nothing about this instance.
    let title = if invite.is_some() { service.look().await?.name } else { "Demand".into() };
    Ok(PlayPage { title, invite })
}
