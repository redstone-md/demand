//! The instance's CurseForge key on the admin page. The key itself is never sent back.

use voltrs::prelude::*;

use crate::app::Notice;
use crate::auth::presentation::guards::{admin, signed_in};
use crate::curseforge::CurseForge;

/// Where admins create a key of their own, free of charge.
pub const CONSOLE: &str = "https://console.curseforge.com";

#[model]
pub struct SaveCurseForgeKey {
    pub key: String,
}

#[action(guard = signed_in, guard = admin)]
async fn save_curseforge_key(ctx: Ctx, input: SaveCurseForgeKey) -> Result<Notice> {
    ctx.state::<CurseForge>().service.save_key(&input.key).await?;
    ctx.revalidate_prefix("/admin");
    Ok(Notice { message: "CurseForge is connected.".into() })
}

#[action(guard = signed_in, guard = admin)]
async fn remove_curseforge_key(ctx: Ctx) -> Result<()> {
    ctx.state::<CurseForge>().service.forget_key().await?;
    ctx.revalidate_prefix("/admin");
    Ok(())
}
