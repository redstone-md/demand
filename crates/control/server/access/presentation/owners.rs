//! Whose a resource is, for lists that mix the viewer's own with granted ones, and whose account a new
//! resource goes to.

use std::collections::HashMap;

use voltrs::prelude::*;

use crate::access::domain::{Actor, Capability};
use crate::auth::Auth;
use crate::auth::domain::User;

/// An account a form can create something for.
#[model]
pub struct OwnerChoice {
    pub id: String,
    pub name: String,
}

/// Names of the owners in one list, each read once.
#[derive(Default)]
pub struct OwnerNames {
    names: HashMap<String, Option<String>>,
}

impl OwnerNames {
    /// The owner's name when it is not the viewer, for a "shared by" mark; `None` for the viewer's own.
    pub async fn of(&mut self, ctx: &Ctx, actor: &Actor, owner_id: &str) -> Result<Option<String>> {
        if owner_id == actor.id() {
            return Ok(None);
        }
        if let Some(name) = self.names.get(owner_id) {
            return Ok(name.clone());
        }
        let name = ctx.state::<Auth>().accounts.find(owner_id).await?.map(|user| user.name);
        self.names.insert(owner_id.to_owned(), name.clone());
        Ok(name)
    }
}

/// The viewer first, then every owner whose `capability` they hold for the whole account.
pub async fn owner_choices(ctx: &Ctx, actor: &Actor, capability: Capability) -> Result<Vec<OwnerChoice>> {
    let mut choices = vec![OwnerChoice { id: actor.id().to_owned(), name: actor.user.name.clone() }];
    for grant in actor.reach(capability).filter(|grant| grant.rights.allows(capability, None)) {
        if let Some(owner) = ctx.state::<Auth>().accounts.find(&grant.grantor_id).await? {
            choices.push(OwnerChoice { id: owner.id, name: owner.name });
        }
    }
    Ok(choices)
}

/// The account a new resource goes to: the viewer's, or `owner` when they hold `capability` there.
pub async fn owner_for(ctx: &Ctx, actor: &Actor, owner: Option<&str>, capability: Capability) -> Result<User> {
    let owner = owner.map(str::trim).filter(|id| !id.is_empty() && *id != actor.id());
    let Some(owner_id) = owner else { return Ok(actor.user.clone()) };
    actor.require(owner_id, capability, None)?;
    ctx.state::<Auth>().accounts.find(owner_id).await?.ok_or_else(Error::not_found)
}
