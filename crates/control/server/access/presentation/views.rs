//! What the Team and invite pages receive.

use voltrs::prelude::*;

use crate::access::application::Member;
use crate::access::domain::{Capability, Invite, Preset, Rights, Scope};

/// Rights as the forms show them.
#[model]
pub struct RightsView {
    pub preset: Preset,
    pub capabilities: Vec<Capability>,
    pub all_servers: bool,
    pub servers: Vec<String>,
}

impl From<Rights> for RightsView {
    fn from(rights: Rights) -> Self {
        let (all_servers, servers) = match rights.scope {
            Scope::All => (true, Vec::new()),
            Scope::Servers { ids } => (false, ids),
        };
        Self { preset: rights.preset, capabilities: rights.capabilities, all_servers, servers }
    }
}

#[model]
pub struct MemberView {
    pub grant_id: String,
    pub user_id: String,
    pub name: String,
    pub email: String,
    pub image: Option<String>,
    pub rights: RightsView,
    /// Unix seconds of their last request that used the grant.
    pub last_seen_at: Option<i64>,
    pub joined_at: i64,
    /// Why the viewer may not edit or remove this member; `None` when they may.
    pub protected: Option<String>,
}

impl From<Member> for MemberView {
    fn from(member: Member) -> Self {
        Self {
            grant_id: member.grant.id,
            user_id: member.user.id,
            name: member.user.name,
            email: member.user.email,
            image: member.user.image,
            rights: member.grant.rights.into(),
            last_seen_at: member.grant.last_seen_at,
            joined_at: member.grant.created_at,
            protected: member.protected.map(str::to_owned),
        }
    }
}

#[model]
pub struct InviteView {
    pub id: String,
    pub email: String,
    pub rights: RightsView,
    pub created_at: i64,
    pub expires_at: i64,
}

impl From<Invite> for InviteView {
    fn from(invite: Invite) -> Self {
        Self {
            id: invite.id,
            email: invite.email,
            rights: invite.rights.into(),
            created_at: invite.created_at,
            expires_at: invite.expires_at,
        }
    }
}

/// A server of the team's owner, for the server picker.
#[model]
pub struct ServerOption {
    pub id: String,
    pub name: String,
}

/// An invite link, shown once after it is made or renewed.
#[model]
pub struct InviteLink {
    pub link: String,
    pub email: String,
    pub emailed: bool,
    pub expires_at: i64,
}
