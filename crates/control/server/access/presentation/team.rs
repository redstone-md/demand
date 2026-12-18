//! The Team page: members of an owner's account, pending invites, and their actions.

use voltrs::prelude::*;

use super::owners::{OwnerChoice, owner_choices, owner_for};
use super::views::{InviteLink, InviteView, MemberView, ServerOption};
use crate::access::Access;
use crate::access::application::{IssuedInvite, RightsDraft};
use crate::access::domain::{Capability, Rights};
use crate::app::{Notice, page_query};
use crate::auth::domain::User;
use crate::auth::presentation::guards::{current_actor, signed_in};
use crate::auth::presentation::limits::RateLimit;
use crate::mail::Lang;
use crate::servers::Servers;

#[model]
struct TeamPage {
    viewer: User,
    /// Whose team is shown.
    owner: OwnerChoice,
    /// Teams the viewer may manage, theirs first.
    teams: Vec<OwnerChoice>,
    /// Whether the viewer may hand out owner, co-owner and member management access here.
    can_grant_ownership: bool,
    members: Vec<MemberView>,
    invites: Vec<InviteView>,
    servers: Vec<ServerOption>,
    /// Whether invites go out by email; otherwise only the link to copy.
    emails: bool,
}

/// The rights part of the invite and member forms, which the page sends as JSON.
#[model]
pub struct RightsFields {
    pub preset: String,
    /// Capability names, for Custom.
    #[serde(default)]
    pub capabilities: Vec<String>,
    #[serde(default)]
    pub all_servers: bool,
    #[serde(default)]
    pub servers: Vec<String>,
}

#[model]
pub struct InviteMember {
    /// The team's owner; empty for the viewer's own.
    #[serde(default)]
    pub owner: Option<String>,
    pub email: String,
    pub rights: RightsFields,
}

#[model]
pub struct UpdateMember {
    pub id: String,
    pub rights: RightsFields,
}

#[model]
pub struct TeamItem {
    pub id: String,
}

#[loader("/team", guard = signed_in)]
async fn team(ctx: Ctx) -> Result<TeamPage> {
    let actor = current_actor(&ctx)?;
    let owner = owner_for(&ctx, &actor, page_query(&ctx, "owner").as_deref(), Capability::MembersManage).await?;
    let access = &ctx.state::<Access>().service;
    let members = access.team(&actor, &owner.id).await?.into_iter().map(MemberView::from).collect();
    let invites = access.pending(&owner.id).await?.into_iter().map(InviteView::from).collect();
    let servers = ctx.state::<Servers>().service.owned_by(&owner.id).await?;
    Ok(TeamPage {
        teams: owner_choices(&ctx, &actor, Capability::MembersManage).await?,
        can_grant_ownership: actor.is_owner_of(&owner.id),
        owner: OwnerChoice { id: owner.id, name: owner.name },
        members,
        invites,
        servers: servers.into_iter().map(|server| ServerOption { id: server.id, name: server.name }).collect(),
        emails: ctx.state::<crate::app::Services>().mailer.kind() == "smtp",
        viewer: actor.user,
    })
}

#[action(guard = signed_in)]
async fn invite_member(ctx: Ctx, input: InviteMember) -> Result<InviteLink> {
    RateLimit::INVITE.check(&ctx).await?;
    let actor = current_actor(&ctx)?;
    let owner = owner_for(&ctx, &actor, input.owner.as_deref(), Capability::MembersManage).await?;
    let rights = settle(&ctx, input.rights, &owner.id).await?;
    let issued = ctx
        .state::<Access>()
        .service
        .invite(&actor, &owner, &input.email, rights, Lang::from_locale(ctx.locale()))
        .await?;
    ctx.revalidate_path("/team");
    Ok(link(issued))
}

#[action(guard = signed_in)]
async fn renew_invite(ctx: Ctx, input: TeamItem) -> Result<InviteLink> {
    let issued =
        ctx.state::<Access>().service.renew(&current_actor(&ctx)?, &input.id, Lang::from_locale(ctx.locale())).await?;
    ctx.revalidate_path("/team");
    Ok(link(issued))
}

#[action(guard = signed_in)]
async fn revoke_invite(ctx: Ctx, input: TeamItem) -> Result<Notice> {
    ctx.state::<Access>().service.revoke(&current_actor(&ctx)?, &input.id).await?;
    ctx.revalidate_path("/team");
    Ok(Notice { message: "Invite revoked.".into() })
}

#[action(guard = signed_in)]
async fn update_member(ctx: Ctx, input: UpdateMember) -> Result<Notice> {
    let actor = current_actor(&ctx)?;
    let access = &ctx.state::<Access>().service;
    let grant = access.grant(&input.id).await?;
    let rights = settle(&ctx, input.rights, &grant.grantor_id).await?;
    access.update_member(&actor, &grant.id, rights).await?;
    ctx.revalidate_path("/team");
    Ok(Notice { message: "Access saved.".into() })
}

#[action(guard = signed_in)]
async fn remove_member(ctx: Ctx, input: TeamItem) -> Result<Notice> {
    ctx.state::<Access>().service.remove_member(&current_actor(&ctx)?, &input.id).await?;
    ctx.revalidate_path("/team");
    Ok(Notice { message: "Member removed.".into() })
}

async fn settle(ctx: &Ctx, fields: RightsFields, owner_id: &str) -> Result<Rights> {
    let servers: Vec<String> =
        ctx.state::<Servers>().service.owned_by(owner_id).await?.into_iter().map(|server| server.id).collect();
    let draft = RightsDraft {
        preset: fields.preset,
        capabilities: fields.capabilities,
        all_servers: fields.all_servers,
        servers: fields.servers,
    };
    draft.settle(&servers)
}

fn link(issued: IssuedInvite) -> InviteLink {
    InviteLink {
        link: issued.link,
        email: issued.invite.email,
        emailed: issued.emailed,
        expires_at: issued.invite.expires_at,
    }
}
