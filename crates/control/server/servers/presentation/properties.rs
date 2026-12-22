//! The properties tab of Minecraft Java servers: its loader names the keys Demand writes itself, and
//! actions read `server.properties` and save the owner's changes through the server's agent.

use std::collections::{BTreeMap, BTreeSet};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use voltrs::prelude::*;

use super::access::{audit, server_for};
use super::pages::{ServerDetailPage, detail};
use crate::access::domain::Capability;
use crate::app::Notice;
use crate::auth::presentation::guards::signed_in;
use crate::games::Games;
use crate::machines::Machines;
use crate::machines::domain::ConsoleEvent;
use crate::servers::Servers;
use crate::servers::application::{IconChange, PropertiesChanges, java_properties};

#[model]
struct PropertiesPage {
    detail: ServerDetailPage,
    /// Keys the egg sets before every start, such as `server-port`; the editor shows them read-only.
    managed: Vec<String>,
}

#[loader("/servers/[id]/properties", guard = signed_in)]
async fn properties(ctx: Ctx) -> Result<PropertiesPage> {
    let detail = detail(&ctx, Capability::ServerSettings).await?;
    let server = server_for(&ctx, ctx.param("id").unwrap_or_default(), Capability::ServerSettings).await?;
    let egg = ctx.state::<Games>().catalog.egg(&server.egg_id).await?;
    // Other games have no such tab.
    let mut managed = egg.as_ref().and_then(java_properties).ok_or_else(Error::not_found)?;
    managed.sort();
    Ok(PropertiesPage { detail, managed })
}

#[model]
pub struct ServerRef {
    pub id: String,
}

#[model]
pub struct PropertyEntry {
    pub key: String,
    pub value: String,
}

/// `server.properties` as the machine has it now.
#[model]
pub struct PropertiesView {
    /// `false` before the server first wrote the file.
    pub exists: bool,
    /// In file order; for duplicated keys the last value, which is the one the game reads.
    pub entries: Vec<PropertyEntry>,
    /// Sent back with a save, which is refused when the file changed meanwhile.
    pub hash: String,
    /// `server-icon.png` as a `data:` URL.
    pub icon: Option<String>,
}

#[model]
pub struct SaveProperties {
    pub id: String,
    pub hash: String,
    /// New values of changed and added keys.
    pub changes: Vec<PropertyEntry>,
    pub removed: Vec<String>,
    /// A new `server-icon.png` as base64; empty removes it, `None` leaves it.
    pub icon: Option<String>,
}

#[action(guard = signed_in)]
async fn read_properties(ctx: Ctx, input: ServerRef) -> Result<PropertiesView> {
    let service = &ctx.state::<Servers>().service;
    let server = server_for(&ctx, &input.id, Capability::ServerSettings).await?;
    let file = service.read_properties(&server, &ctx.state::<Machines>().service).await?;
    Ok(PropertiesView {
        exists: file.exists,
        entries: file.entries.into_iter().map(|(key, value)| PropertyEntry { key, value }).collect(),
        hash: file.hash,
        icon: file.icon.map(|bytes| format!("data:image/png;base64,{}", STANDARD.encode(bytes))),
    })
}

#[action(guard = signed_in)]
async fn save_properties(ctx: Ctx, input: SaveProperties) -> Result<Notice> {
    let service = &ctx.state::<Servers>().service;
    let server = server_for(&ctx, &input.id, Capability::ServerSettings).await?;
    let icon = match input.icon.as_deref() {
        None => None,
        Some("") => Some(IconChange::Remove),
        Some(text) => Some(IconChange::png(STANDARD.decode(text).unwrap_or_default())?),
    };
    let changes = PropertiesChanges {
        hash: input.hash,
        changes: input.changes.into_iter().map(|entry| (entry.key, entry.value)).collect::<BTreeMap<_, _>>(),
        removed: input.removed.into_iter().collect::<BTreeSet<_>>(),
        icon,
    };
    service.save_properties(&server, &ctx.state::<Machines>().service, changes).await?;
    audit(&ctx, &server, ConsoleEvent::Settings, "server.properties");
    Ok(Notice { message: "Saved.".into() })
}
