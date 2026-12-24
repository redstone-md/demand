//! The viewer's own packs: a server saved as one, its file and its end. `search_packs` with the source `file`
//! lists them.

use std::path::Path;

use bytes::Bytes;
use memmap2::Mmap;
use url::form_urlencoded::byte_serialize;
use voltrs::prelude::*;

use crate::access::domain::Capability;
use crate::app::{Notice, ResultExt};
use crate::auth::presentation::guards::{current_user, signed_in};
use crate::auth::presentation::limits::RateLimit;
use crate::machines::Machines;
use crate::machines::domain::ConsoleEvent;
use crate::packs::Packs;
use crate::packs::application::{Capture, CaptureJob};
use crate::packs::presentation::server::ServerPackId;
use crate::servers::presentation::access::{audit, server_for};

/// Servers one address may save as packs in an hour.
const SAVED: RateLimit = RateLimit::new("pack-save", 20, 3600);
const MAX_LABEL: usize = 60;

#[model]
pub struct SaveServerPack {
    pub id: String,
    /// The pack's name.
    pub name: String,
    /// Its version, such as `1.0`.
    pub version: String,
}

#[model]
pub struct SavedPackId {
    /// The pack's `id` in `search_packs`.
    pub id: String,
}

#[model]
pub struct PackSave {
    /// `None` when none ran in the last minutes.
    job: Option<CaptureJob>,
}

/// Saves a server with mods as a pack of the viewer: its mods, configs and scripts, without the world. Runs as a
/// background job; `pack_save` follows it.
#[action(guard = signed_in)]
async fn save_server_pack(ctx: Ctx, input: SaveServerPack) -> Result<Notice> {
    let server = server_for(&ctx, &input.id, Capability::ServerFiles).await?;
    let (name, version) = (label("name", &input.name)?, label("version", &input.version)?);
    SAVED.check(&ctx).await?;
    audit(&ctx, &server, ConsoleEvent::Files, &format!("{name} {version}"));
    let capture = Capture { server, user_id: current_user(&ctx)?.id, name, version };
    ctx.state::<Packs>().service().capture(capture, ctx.state::<Machines>().service.clone()).await?;
    Ok(Notice { message: "Saving the server as a pack.".into() })
}

fn label(field: &'static str, value: &str) -> Result<String> {
    let value = value.trim();
    if value.is_empty() || value.chars().count() > MAX_LABEL || value.chars().any(char::is_control) {
        return Err(Error::validation([(field, format!("Use 1 to {MAX_LABEL} characters"))]));
    }
    Ok(value.to_owned())
}

/// How the save of a server as a pack goes.
#[action(guard = signed_in)]
async fn pack_save(ctx: Ctx, input: ServerPackId) -> Result<PackSave> {
    let server = server_for(&ctx, &input.id, Capability::ServerFiles).await?;
    Ok(PackSave { job: ctx.state::<Packs>().service().capture_job(&server.id) })
}

/// Deletes one of the viewer's own packs. Servers made from it stay as they are.
#[action(guard = signed_in)]
async fn delete_saved_pack(ctx: Ctx, input: SavedPackId) -> Result<Notice> {
    ctx.state::<Packs>().service().delete_saved(&current_user(&ctx)?.id, &input.id).await?;
    Ok(Notice { message: "Deleted.".into() })
}

/// One of the viewer's own packs as an `.mrpack`.
#[get("/api/packs/[id]/file", guard = signed_in)]
async fn saved_pack_file(ctx: Ctx) -> Result<Response> {
    let id = ctx.param("id").unwrap_or_default();
    let (pack, path) = ctx.state::<Packs>().service().saved_file(&current_user(&ctx)?.id, id).await?;
    let mut response = Response::new(StatusCode::OK, mapped(&path).or_internal("cannot read the modpack")?);
    let name = format!("{}-{}.mrpack", pack.title, pack.version_name);
    let plain: String =
        name.chars().map(|c| if c.is_ascii_alphanumeric() || matches!(c, '.' | '-') { c } else { '_' }).collect();
    let full: String = byte_serialize(name.as_bytes()).collect::<String>().replace('+', "%20").replace('*', "%2A");
    response.set_header("content-type", "application/x-modrinth-modpack+zip");
    response.set_header("content-disposition", &format!("attachment; filename=\"{plain}\"; filename*=UTF-8''{full}"));
    response.set_header("cache-control", "private, no-store");
    Ok(response)
}

/// The file's content without a copy in memory.
fn mapped(path: &Path) -> std::io::Result<Bytes> {
    let file = std::fs::File::open(path)?;
    // SAFETY: a kept pack is named by its digest and never written to again; one that is deleted or replaced
    // stays readable through this mapping.
    let map = unsafe { Mmap::map(&file)? };
    Ok(Bytes::from_owner(map))
}
