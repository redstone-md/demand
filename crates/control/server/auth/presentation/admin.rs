//! The admin area: user counts, the user list with search, role changes and removal.

use voltrs::prelude::*;

use super::guards::{admin, current_actor, current_user, signed_in};
use crate::access::Access;
use crate::app::Services;
use crate::auth::Auth;
use crate::auth::domain::{Registration, Role, User};
use crate::connections::Connections;
use crate::curseforge::CurseForge;
use crate::curseforge::domain::KeySource;
use crate::notifications::Notifications;
use crate::packs::Packs;

const PER_PAGE: u64 = 20;

#[model]
struct AdminOverview {
    viewer: User,
    users: u64,
    registration: Registration,
    database: String,
    cache: String,
    mail: String,
    /// Where the instance's CurseForge key comes from.
    curseforge: KeySource,
}

#[model]
struct AdminUsers {
    viewer: User,
    users: Vec<User>,
    total: u64,
    page: u64,
    pages: u64,
    query: String,
}

#[model]
#[derive(Default)]
struct UserFilter {
    q: Option<String>,
    page: Option<u64>,
}

#[model]
pub struct SetRole {
    pub id: String,
    pub role: Role,
}

#[model]
pub struct DeleteUser {
    pub id: String,
}

#[model]
pub struct SetRegistration {
    pub registration: Registration,
}

#[loader("/admin", guard = signed_in, guard = admin)]
async fn overview(ctx: Ctx) -> Result<AdminOverview> {
    let services = ctx.state::<Services>();
    Ok(AdminOverview {
        viewer: current_user(&ctx)?,
        users: ctx.state::<Auth>().accounts.count().await?,
        registration: ctx.state::<Auth>().accounts.registration().await?,
        database: services.db.kind().into(),
        cache: services.cache.kind().into(),
        mail: services.mailer.kind().into(),
        curseforge: ctx.state::<CurseForge>().service.key_source().await?,
    })
}

#[loader("/admin/users", guard = signed_in, guard = admin)]
async fn users(ctx: Ctx) -> Result<AdminUsers> {
    let filter: UserFilter = ctx.query().unwrap_or_default();
    let query = filter.q.unwrap_or_default();
    let page = filter.page.unwrap_or(1).max(1);
    let result = ctx.state::<Auth>().accounts.list(&query, page, PER_PAGE).await?;
    Ok(AdminUsers {
        viewer: current_user(&ctx)?,
        pages: result.total.div_ceil(PER_PAGE).max(1),
        users: result.users,
        total: result.total,
        page,
        query,
    })
}

#[action(guard = signed_in, guard = admin)]
async fn set_registration(ctx: Ctx, input: SetRegistration) -> Result<()> {
    ctx.state::<Auth>().accounts.set_registration(input.registration).await?;
    ctx.revalidate_prefix("/admin");
    Ok(())
}

#[action(guard = signed_in, guard = admin)]
async fn set_user_role(ctx: Ctx, input: SetRole) -> Result<()> {
    protect(&ctx, &input.id).await?;
    ctx.state::<Auth>().accounts.set_role(&current_user(&ctx)?, &input.id, input.role).await?;
    ctx.revalidate_prefix("/admin");
    Ok(())
}

#[action(guard = signed_in, guard = admin)]
async fn delete_user(ctx: Ctx, input: DeleteUser) -> Result<()> {
    if current_user(&ctx)?.id == input.id {
        return Err(Error::bad_request("delete your own account from the settings page"));
    }
    protect(&ctx, &input.id).await?;
    ctx.state::<Auth>().accounts.delete(&input.id).await?;
    ctx.state::<Access>().service.forget_user(&input.id).await?;
    ctx.state::<Notifications>().service.forget_owner(&input.id).await?;
    ctx.state::<Packs>().service().forget_owner(&input.id).await?;
    ctx.state::<Connections>().service.forget_user(&input.id).await?;
    ctx.revalidate_prefix("/admin");
    Ok(())
}

/// Stored roles and accounts change only by admins in their own right, never against the first account or
/// the accounts that invited them.
async fn protect(ctx: &Ctx, target_id: &str) -> Result<()> {
    ctx.state::<Access>().service.may_administer(&current_actor(ctx)?, target_id).await
}
