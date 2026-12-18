//! Who may hand out or take back which rights: ownership stays with owners, and nobody can act against
//! the accounts that invited them.

use std::collections::HashSet;

use voltrs::{Error, Result};

use super::{Actor, Capability, Grant, Rights, Scope};

/// The invite chain of the whole instance and its first account.
pub struct MemberPolicy<'a> {
    /// Every grant, so the chain can be followed across teams.
    grants: &'a [Grant],
    /// The first account ever created: it set the instance up and can never be removed.
    first_account: Option<&'a str>,
}

impl<'a> MemberPolicy<'a> {
    pub fn new(grants: &'a [Grant], first_account: Option<&'a str>) -> Self {
        Self { grants, first_account }
    }

    /// Everyone up the invite chain of `user_id`: who invited them, who invited that account, and so on.
    pub fn inviters(&self, user_id: &str) -> HashSet<String> {
        let mut found = HashSet::new();
        let mut queue = vec![user_id.to_owned()];
        while let Some(current) = queue.pop() {
            for grant in self.grants.iter().filter(|grant| grant.grantee_id == current) {
                if grant.invited_by != user_id && found.insert(grant.invited_by.clone()) {
                    queue.push(grant.invited_by.clone());
                }
            }
        }
        found
    }

    /// Why `actor` may not remove, demote or edit `target_id`, if they may not; `None` when nothing protects it.
    pub fn protection(&self, actor: &Actor, target_id: &str) -> Option<&'static str> {
        if self.first_account == Some(target_id) && actor.id() != target_id {
            return Some("The first account of this Demand cannot be removed or changed.");
        }
        if self.inviters(actor.id()).contains(target_id) {
            return Some("You cannot remove or change the account that invited you, or anyone above it.");
        }
        None
    }

    /// Checks that `actor` may change or remove the grant `existing` in its grantor's team.
    pub fn may_manage(&self, actor: &Actor, existing: &Grant) -> Result<()> {
        actor.require(&existing.grantor_id, Capability::MembersManage, None)?;
        if let Some(reason) = self.protection(actor, &existing.grantee_id) {
            return Err(Error::forbidden(reason));
        }
        if existing.grantee_id == actor.id() && !actor.is_owner_of(&existing.grantor_id) {
            return Err(Error::forbidden("You cannot change your own access. Ask an owner."));
        }
        may_grant(actor, &existing.grantor_id, &existing.rights)
    }
}

/// Checks that `actor` may hand out `rights` in the team of `owner_id`. Owners and co-owners, and the right
/// to manage members, are handed out and taken back only by owners; anyone else hands out at most what they
/// hold themselves, on the servers they reach.
pub fn may_grant(actor: &Actor, owner_id: &str, rights: &Rights) -> Result<()> {
    if actor.is_owner_of(owner_id) {
        return Ok(());
    }
    if rights.preset.is_ownership() || rights.capabilities.contains(&Capability::MembersManage) {
        return Err(Error::forbidden("Only an owner can grant or change owner, co-owner or member management access."));
    }
    let within = rights.capabilities.iter().all(|capability| match (&rights.scope, capability.is_server()) {
        (Scope::Servers { ids }, true) => ids.iter().all(|id| actor.can(owner_id, *capability, Some(id))),
        _ => actor.can(owner_id, *capability, None),
    });
    if !within {
        return Err(Error::forbidden("You can only give access you have yourself, on the servers you reach."));
    }
    Ok(())
}
