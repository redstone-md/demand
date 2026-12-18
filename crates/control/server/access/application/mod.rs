//! Use cases of access: the per-request actor, invites, and managing a team's members.

mod draft;
mod guard;
mod invites;
mod members;
#[cfg(test)]
mod tests;

use std::sync::Arc;

pub use draft::RightsDraft;
pub use invites::IssuedInvite;
pub use members::Member;

use crate::access::domain::{GrantRepository, InviteRepository};
use crate::auth::application::AccountService;
use crate::mail::Mailer;

pub struct AccessService {
    grants: Arc<dyn GrantRepository>,
    invites: Arc<dyn InviteRepository>,
    accounts: Arc<AccountService>,
    mailer: Mailer,
    /// Public origin for invite links.
    app_url: String,
}

impl AccessService {
    pub fn new(
        grants: Arc<dyn GrantRepository>,
        invites: Arc<dyn InviteRepository>,
        accounts: Arc<AccountService>,
        mailer: Mailer,
        app_url: String,
    ) -> Self {
        Self { grants, invites, accounts, mailer, app_url }
    }
}
