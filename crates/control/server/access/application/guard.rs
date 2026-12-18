//! The actor of a request, and the clean-up when an account goes.

use voltrs::{Error, Result};

use super::AccessService;
use crate::access::domain::{Actor, MemberPolicy, Preset};
use crate::app::now;
use crate::auth::domain::{Role, User};

/// How stale `last_seen_at` may get before a request writes it again.
const SEEN_EVERY: i64 = 60;

impl AccessService {
    /// The user with the grants they hold now. An Owner grant from an instance admin makes the user an admin
    /// too, so two people can run the instance; removing the grant takes that away on the next request.
    pub async fn actor(&self, user: User) -> Result<Actor> {
        let grants = self.grants.for_grantee(&user.id).await?;
        let at = now();
        let stale: Vec<String> = grants
            .iter()
            .filter(|grant| grant.last_seen_at.is_none_or(|seen| at - seen >= SEEN_EVERY))
            .map(|grant| grant.id.clone())
            .collect();
        if !stale.is_empty() {
            self.grants.touch(&stale, at).await?;
        }
        if user.role != Role::Admin {
            for grant in grants.iter().filter(|grant| grant.rights.preset == Preset::Owner) {
                let grantor = self.accounts.find(&grant.grantor_id).await?;
                if grantor.is_some_and(|grantor| grantor.role == Role::Admin) {
                    return Ok(Actor::delegated_admin(user, grants));
                }
            }
        }
        Ok(Actor::new(user, grants))
    }

    /// Why `actor` may not delete or demote the account `target_id`, if something protects it.
    pub async fn protection(&self, actor: &Actor, target_id: &str) -> Result<Option<&'static str>> {
        let grants = self.grants.all().await?;
        let first = self.accounts.first().await?.map(|user| user.id);
        Ok(MemberPolicy::new(&grants, first.as_deref()).protection(actor, target_id))
    }

    /// Checks that `actor` may change the stored role of, or delete, the account `target_id`: only admins by
    /// their stored role, and never against the first account or the accounts that invited them.
    pub async fn may_administer(&self, actor: &Actor, target_id: &str) -> Result<()> {
        if !actor.is_stored_admin() {
            return Err(Error::forbidden(
                "Only an admin in their own right can change roles or delete accounts; owner access does not include it.",
            ));
        }
        match self.protection(actor, target_id).await? {
            Some(reason) => Err(Error::forbidden(reason)),
            None => Ok(()),
        }
    }

    /// Removes the grants and invites the account gives or holds, when it is deleted.
    pub async fn forget_user(&self, user_id: &str) -> Result<()> {
        self.grants.delete_for_user(user_id).await?;
        self.invites.delete_for_user(user_id).await
    }
}
