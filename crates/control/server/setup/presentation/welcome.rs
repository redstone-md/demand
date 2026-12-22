//! The welcome of an invited member: once, a card or two about what they can do here. And the story of how Demand
//! works, for anyone to watch again.

use voltrs::prelude::*;

use crate::access::domain::Capability;
use crate::access::presentation::owners::OwnerNames;
use crate::auth::domain::User;
use crate::auth::presentation::guards::{current_actor, current_user, signed_in};
use crate::servers::presentation::list::server_views;
use crate::servers::presentation::view::ServerView;
use crate::setup::Setup;
use crate::setup::domain::Mark;

/// Servers the welcome shows at most.
const SHOWN: u64 = 3;

#[model]
struct WelcomePage {
    viewer: User,
    /// Who shares servers with the viewer.
    hosts: Vec<String>,
    /// What the viewer may do on the servers shared with them.
    capabilities: Vec<Capability>,
    servers: Vec<ServerView>,
}

#[model]
struct TourPage {
    viewer: User,
}

#[loader("/welcome", guard = signed_in)]
async fn welcome(ctx: Ctx) -> Result<WelcomePage> {
    let actor = current_actor(&ctx)?;
    if ctx.state::<Setup>().service.has_seen(actor.id(), Mark::Welcome).await? {
        return Err(redirect("/servers"));
    }
    let mut names = OwnerNames::default();
    let mut hosts = Vec::new();
    for grant in actor.reach(Capability::ServerView) {
        hosts.extend(names.of(&ctx, &actor, &grant.grantor_id).await?);
    }
    let allowed = |capability: &Capability| actor.reach(*capability).next().is_some();
    let capabilities = Capability::ALL.into_iter().filter(allowed).collect();
    let (servers, _) = server_views(&ctx, &actor, 0, SHOWN).await?;
    Ok(WelcomePage { hosts, capabilities, servers, viewer: actor.user })
}

#[loader("/tour", guard = signed_in)]
async fn tour(ctx: Ctx) -> Result<TourPage> {
    Ok(TourPage { viewer: current_user(&ctx)? })
}
