//! A team: the accounts holding grants from one owner, and changing or removing them.

use voltrs::{Error, Result};

use super::AccessService;
use crate::access::domain::{Actor, Grant, MemberPolicy, Rights, may_grant};
use crate::app::now;
use crate::auth::domain::User;

/// A member of a team, with why the viewer may not change them, if they may not.
pub struct Member {
    pub grant: Grant,
    pub user: User,
    pub protected: Option<&'static str>,
}

impl AccessService {
    /// The members of `owner_id`'s team, oldest first, as `actor` sees them.
    pub async fn team(&self, actor: &Actor, owner_id: &str) -> Result<Vec<Member>> {
        let all = self.grants.all().await?;
        let first = self.accounts.first().await?.map(|user| user.id);
        let policy = MemberPolicy::new(&all, first.as_deref());
        let mut members = Vec::new();
        for grant in all.iter().filter(|grant| grant.grantor_id == owner_id) {
            let Some(user) = self.accounts.find(&grant.grantee_id).await? else { continue };
            let protected = policy.may_manage(actor, grant).err().map(|_| {
                policy.protection(actor, &grant.grantee_id).unwrap_or("Only an owner can change this member.")
            });
            members.push(Member { grant: grant.clone(), user, protected });
        }
        Ok(members)
    }

    /// Replaces the rights of a member; the next request of theirs uses them.
    pub async fn update_member(&self, actor: &Actor, grant_id: &str, rights: Rights) -> Result<Grant> {
        let existing = self.managed_grant(actor, grant_id).await?;
        may_grant(actor, &existing.grantor_id, &rights)?;
        self.grants.set_rights(&existing.id, &rights, now()).await?;
        Ok(Grant { rights, ..existing })
    }

    /// Takes a member's access away; their next request no longer reaches the owner's resources.
    pub async fn remove_member(&self, actor: &Actor, grant_id: &str) -> Result<Grant> {
        let existing = self.managed_grant(actor, grant_id).await?;
        self.grants.delete(&existing.id).await?;
        Ok(existing)
    }

    /// A grant of the team, for loading its server ids before an edit.
    pub async fn grant(&self, id: &str) -> Result<Grant> {
        self.grants.get(id).await?.ok_or_else(Error::not_found)
    }

    async fn managed_grant(&self, actor: &Actor, grant_id: &str) -> Result<Grant> {
        let existing = self.grant(grant_id).await?;
        let all = self.grants.all().await?;
        let first = self.accounts.first().await?.map(|user| user.id);
        MemberPolicy::new(&all, first.as_deref()).may_manage(actor, &existing)?;
        Ok(existing)
    }
}
