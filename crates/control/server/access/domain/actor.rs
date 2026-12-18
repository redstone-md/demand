//! The signed-in user with every grant they hold: answers "may this user do C on R of owner O".

use voltrs::{Error, Result};

use super::{Capability, Grant, Preset};
use crate::auth::domain::{Role, User};

/// Built once per request, so a grant removed or changed applies to the next request.
#[derive(Clone, Debug)]
pub struct Actor {
    pub user: User,
    /// Grants where the user is the grantee.
    grants: Vec<Grant>,
    /// Admin only through an Owner grant from an admin, not by the stored role.
    delegated_admin: bool,
}

impl Actor {
    pub fn new(user: User, grants: Vec<Grant>) -> Self {
        Self { user, grants, delegated_admin: false }
    }

    /// An actor made admin for this request by an Owner grant from an admin; `user.role` is raised to match.
    pub fn delegated_admin(mut user: User, grants: Vec<Grant>) -> Self {
        user.role = Role::Admin;
        Self { user, grants, delegated_admin: true }
    }

    pub fn id(&self) -> &str {
        &self.user.id
    }

    /// Instance admins reach every resource, as before grants existed.
    pub fn is_admin(&self) -> bool {
        self.user.role == Role::Admin
    }

    /// An admin by the stored role. Only these change stored roles or delete accounts: a delegated admin
    /// could otherwise make a second account a lasting admin that no grant revocation takes back.
    pub fn is_stored_admin(&self) -> bool {
        self.is_admin() && !self.delegated_admin
    }

    /// Whether the user may use `capability` on what `owner_id` owns; `server_id` names the server for
    /// server capabilities. Owners are never restricted on their own resources.
    pub fn can(&self, owner_id: &str, capability: Capability, server_id: Option<&str>) -> bool {
        if self.user.id == owner_id || self.is_admin() {
            return true;
        }
        self.grant_from(owner_id).is_some_and(|grant| grant.rights.allows(capability, server_id))
    }

    /// As `can`, as an error: a 404 when the user may not even see the server or owner, so its existence
    /// does not leak, and a 403 when they may see it but not do this.
    pub fn require(&self, owner_id: &str, capability: Capability, server_id: Option<&str>) -> Result<()> {
        if self.can(owner_id, capability, server_id) {
            return Ok(());
        }
        let sees = match server_id {
            Some(_) => self.can(owner_id, Capability::ServerView, server_id),
            None => self.grant_from(owner_id).is_some(),
        };
        if sees {
            Err(Error::forbidden(format!("Your access does not include {}.", capability.as_str())))
        } else {
            Err(Error::not_found())
        }
    }

    /// Everything the user may do on one server, for pages to show only what works.
    pub fn capabilities(&self, owner_id: &str, server_id: Option<&str>) -> Vec<Capability> {
        Capability::ALL.into_iter().filter(|c| self.can(owner_id, *c, server_id)).collect()
    }

    /// The grants that allow `capability` on at least one resource, for lists of other owners' things.
    pub fn reach(&self, capability: Capability) -> impl Iterator<Item = &Grant> {
        self.grants.iter().filter(move |grant| grant.rights.capabilities.contains(&capability))
    }

    pub fn grant_from(&self, owner_id: &str) -> Option<&Grant> {
        self.grants.iter().find(|grant| grant.grantor_id == owner_id)
    }

    /// Whether the user holds the Owner preset from `owner_id`, which may hand out ownership in turn.
    pub fn is_owner_of(&self, owner_id: &str) -> bool {
        self.user.id == owner_id
            || self.is_admin()
            || self.grant_from(owner_id).is_some_and(|grant| grant.rights.preset == Preset::Owner)
    }
}
