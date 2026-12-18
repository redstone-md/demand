//! The Storage page: the owner's targets, with add, check and delete.

use voltrs::prelude::*;

use super::views::TargetView;
use crate::app::Notice;
use crate::auth::domain::User;
use crate::auth::presentation::guards::{current_user, signed_in};
use crate::storage::Storage;
use crate::storage::application::{DriveOption, TargetDraft};

#[model]
struct StoragePage {
    viewer: User,
    targets: Vec<TargetView>,
    /// Every drive, with whether this instance can connect it.
    drives: Vec<DriveOption>,
}

#[model]
pub struct AddStorageTarget {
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
    let viewer = current_user(&ctx)?;
    let storage = ctx.state::<Storage>().service()?;
    let mut targets = Vec::new();
    for target in storage.targets(&viewer.id).await? {
        let space = storage.space(&target).await?;
        targets.push(TargetView::new(target, Some(space)));
    }
    Ok(StoragePage { viewer, targets, drives: storage.drive_options() })
}

#[action(guard = signed_in)]
async fn add_storage_target(ctx: Ctx, input: AddStorageTarget) -> Result<Notice> {
    let owner = current_user(&ctx)?;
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
    let machine = ctx.state::<Storage>().service()?.check_target(&current_user(&ctx)?, &input.id).await?;
    Ok(Notice { message: machine })
}

#[action(guard = signed_in)]
async fn delete_storage_target(ctx: Ctx, input: StorageTargetId) -> Result<Notice> {
    let target = ctx.state::<Storage>().service()?.remove_target(&current_user(&ctx)?, &input.id).await?;
    ctx.revalidate_path("/storage");
    Ok(Notice { message: format!("Deleted {}.", target.name) })
}
