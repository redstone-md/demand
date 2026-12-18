//! Grants and invites: what one account lets another do with its resources.

use voltrs::prelude::*;

use super::{Capability, Preset};

/// Which of the owner's servers the server capabilities reach.
#[model]
#[derive(Clone, Debug, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Scope {
    All,
    /// Only these server ids; a server deleted later simply matches nothing.
    Servers {
        ids: Vec<String>,
    },
}

impl Scope {
    pub fn covers(&self, server_id: Option<&str>) -> bool {
        match (self, server_id) {
            (Self::All, _) => true,
            (Self::Servers { ids }, Some(id)) => ids.iter().any(|allowed| allowed == id),
            // Work on no particular server, such as creating one, needs the whole fleet.
            (Self::Servers { .. }, None) => false,
        }
    }
}

/// What a grant or an invite hands out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rights {
    pub preset: Preset,
    pub capabilities: Vec<Capability>,
    pub scope: Scope,
}

impl Rights {
    pub fn allows(&self, capability: Capability, server_id: Option<&str>) -> bool {
        self.capabilities.contains(&capability) && (!capability.is_server() || self.scope.covers(server_id))
    }
}

/// Why an invite cannot add a second grant between the same accounts.
pub const ALREADY_MEMBER: &str = "You are already a member of this team. Ask an owner to change your access.";

/// Access of the grantee to the resources of the grantor.
#[derive(Clone, Debug)]
pub struct Grant {
    pub id: String,
    /// The account whose resources the grant opens.
    pub grantor_id: String,
    pub grantee_id: String,
    /// Who created the grant: the grantor, or a member allowed to manage the grantor's team.
    pub invited_by: String,
    pub rights: Rights,
    /// Unix seconds.
    pub created_at: i64,
    pub updated_at: i64,
    /// The last request that used the grant, to the minute.
    pub last_seen_at: Option<i64>,
}

/// A pending invitation; only the hash of its link's token is stored.
#[derive(Clone, Debug)]
pub struct Invite {
    pub id: String,
    pub grantor_id: String,
    pub invited_by: String,
    /// Normalised: lowercase, trimmed.
    pub email: String,
    pub token_hash: String,
    pub rights: Rights,
    pub created_at: i64,
    pub expires_at: i64,
}

impl Invite {
    /// Whether the invite was sent to `email`, compared the way addresses are stored.
    pub fn is_for(&self, email: &str) -> bool {
        email.trim().to_lowercase() == self.email
    }

    /// The address with only its first letter and domain shown, for telling a different account that the
    /// link is not theirs without giving the whole address away.
    pub fn masked_email(&self) -> String {
        match self.email.split_once('@') {
            Some((local, domain)) => {
                let first: String = local.chars().take(1).collect();
                format!("{first}…@{domain}")
            }
            None => "another address".to_owned(),
        }
    }
}
