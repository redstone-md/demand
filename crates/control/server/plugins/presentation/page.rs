//! The plugins tab's loader. It stays light, since the tab reloads with the server's status: the installed
//! list and the catalog come from actions the page calls itself.

use voltrs::prelude::*;

use super::views::PlatformView;
use crate::access::domain::Capability;
use crate::auth::presentation::guards::{current_actor, signed_in};
use crate::machines::Machines;
use crate::plugins::Plugins;
use crate::plugins::application::Target;
use crate::plugins::domain::Software;
use crate::servers::Servers;
use crate::servers::application::{MAX_PART, MAX_UPLOAD};
use crate::servers::presentation::access::server_for;
use crate::servers::presentation::pages::{ServerDetailPage, detail};

/// Servers offered instead when this one cannot load extensions.
const ALTERNATIVES: u64 = 100;

/// Another server of the viewer that loads plugins or mods.
#[model]
pub struct ServerLink {
    pub id: String,
    pub name: String,
    pub software: String,
}

#[model]
struct PluginsPage {
    detail: ServerDetailPage,
    /// `None` when the server's software loads no extensions.
    platform: Option<PlatformView>,
    /// Filled only when `platform` is `None`.
    alternatives: Vec<ServerLink>,
    /// The largest jar an upload takes, in bytes.
    max_upload: u64,
    /// Bytes one part of it takes.
    max_part: u64,
}

#[loader("/servers/[id]/plugins", guard = signed_in)]
async fn plugins(ctx: Ctx) -> Result<PluginsPage> {
    let detail = detail(&ctx, Capability::ServerFiles).await?;
    let actor = current_actor(&ctx)?;
    let servers = &ctx.state::<Servers>().service;
    let server = servers.authorize(&actor, ctx.param("id").unwrap_or_default(), Capability::ServerFiles).await?;
    let platform = ctx.state::<Plugins>().service.platform(&server, &ctx.state::<Machines>().service).await;
    let mut alternatives = Vec::new();
    if platform.is_none() {
        for other in servers.list(&actor, 0, ALTERNATIVES).await?.servers {
            if let Some(software) = Software::detect(&other.egg_name).filter(|_| other.id != server.id) {
                alternatives.push(ServerLink { id: other.id, name: other.name, software: software.label().into() });
            }
        }
    }
    Ok(PluginsPage {
        detail,
        platform: platform.as_ref().map(PlatformView::from),
        alternatives,
        max_upload: MAX_UPLOAD,
        max_part: MAX_PART as u64,
    })
}

/// The server `id` as the target of a plugin operation, if the viewer may manage its files.
pub async fn target_of(ctx: &Ctx, id: &str) -> Result<Target> {
    let server = server_for(ctx, id, Capability::ServerFiles).await?;
    ctx.state::<Plugins>().service.target(&server, &ctx.state::<Machines>().service).await
}
