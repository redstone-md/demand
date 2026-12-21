//! The Storage page: the viewer's targets and those shared with them, with add, check and delete.

use voltrs::prelude::*;

use super::views::TargetView;
use crate::access::domain::Capability;
use crate::access::presentation::owners::{OwnerChoice, OwnerNames, owner_choices, owner_for};
use crate::app::Notice;
use crate::auth::domain::User;
use crate::auth::presentation::guards::{current_actor, signed_in};
use crate::storage::Storage;
use crate::storage::application::{DriveOption, TargetDraft};

#[model]
struct StoragePage {
    viewer: User,
    /// The viewer's targets, then those of owners who let them manage storage.
    targets: Vec<TargetView>,
    /// Accounts a new target can be added to, the viewer's first.
    owners: Vec<OwnerChoice>,
    /// Every drive, with whether this instance can connect it.
    drives: Vec<DriveOption>,
}

#[model]
pub struct AddStorageTarget {
    /// The account the target goes to; empty for the viewer's own.
    pub owner: Option<String>,
    pub kind: String,
    pub name: String,
    pub endpoint: Option<String>,
    pub region: Option<String>,
    pub bucket: Option<String>,
    pub prefix: Option<String>,
    pub access_key_id: Option<String>,
    pub secret: Option<String>,
    pub path: Option<String>,
}

#[model]
pub struct StorageTargetId {
    pub id: String,
}

#[loader("/storage", guard = signed_in)]
async fn storage(ctx: Ctx) -> Result<StoragePage> {
    let actor = current_actor(&ctx)?;
    let storage = ctx.state::<Storage>().service()?;
    let owners = owner_choices(&ctx, &actor, Capability::StorageManage).await?;
    let mut names = OwnerNames::default();
    let mut targets = Vec::new();
    for owner in &owners {
        for target in storage.targets(&owner.id).await? {
            let space = storage.space(&target, None).await?;
            let owner_name = names.of(&ctx, &actor, &target.owner_id).await?;
            targets.push(TargetView::new(target, Some(space)).owned_by(owner_name));
        }
    }
    Ok(StoragePage { viewer: actor.user, targets, owners, drives: storage.drive_options() })
}

#[action(guard = signed_in)]
async fn add_storage_target(ctx: Ctx, input: AddStorageTarget) -> Result<Notice> {
    let actor = current_actor(&ctx)?;
    let owner = owner_for(&ctx, &actor, input.owner.as_deref(), Capability::StorageManage).await?;
    let draft = TargetDraft {
        kind: input.kind,
        name: input.name,
        endpoint: input.endpoint.unwrap_or_default(),
        region: input.region.unwrap_or_default(),
        bucket: input.bucket.unwrap_or_default(),
        prefix: input.prefix.unwrap_or_default(),
        access_key_id: input.access_key_id.unwrap_or_default(),
        secret: input.secret.unwrap_or_default(),
        path: input.path.unwrap_or_default(),
    };
    let target = ctx.state::<Storage>().service()?.add_target(&owner, draft).await?;
    ctx.revalidate_path("/storage");
    Ok(Notice { message: format!("Added {}.", target.name) })
}

#[action(guard = signed_in)]
async fn check_storage_target(ctx: Ctx, input: StorageTargetId) -> Result<Notice> {
    let machine = ctx.state::<Storage>().service()?.check_target(&current_actor(&ctx)?, &input.id).await?;
    Ok(Notice { message: machine })
}

#[action(guard = signed_in)]
async fn delete_storage_target(ctx: Ctx, input: StorageTargetId) -> Result<Notice> {
    let target = ctx.state::<Storage>().service()?.remove_target(&current_actor(&ctx)?, &input.id).await?;
    ctx.revalidate_path("/storage");
    Ok(Notice { message: format!("Deleted {}.", target.name) })
}
