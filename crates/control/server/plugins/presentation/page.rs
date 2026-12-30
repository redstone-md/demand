//! The plugins tab's loader. It stays light, since the tab reloads with the server's status: the installed
//! list and the catalog come from actions the page calls itself.

use voltrs::prelude::*;

use super::views::PlatformView;
use crate::access::domain::Capability;
use crate::app::Notice;
use crate::auth::presentation::guards::{current_actor, current_user, signed_in};
use crate::machines::Machines;
use crate::plugins::Plugins;
use crate::plugins::application::{Framework, Live, Target};
use crate::plugins::domain::{Software, framework};
use crate::servers::Servers;
use crate::servers::application::{MAX_PART, MAX_UPLOAD};
use crate::servers::domain::Server;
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
    /// What a Rust server loads plugins with: `oxide`, `carbon`, or without plugins `vanilla` or `new-engine`; `None` for other games.
    framework: Option<String>,
    /// The server gets a machine only while it runs, and its files with it.
    away: bool,
    /// Filled only when neither of the first two is there.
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
    let framework = framework(&server).map(str::to_owned);
    if platform.is_none() && framework.is_none() {
        for other in servers.list(&actor, 0, ALTERNATIVES).await?.servers {
            if let Some(software) = Software::of(&other).filter(|_| other.id != server.id) {
                alternatives.push(ServerLink { id: other.id, name: other.name, software: software.label().into() });
            }
        }
    }
    Ok(PluginsPage {
        detail,
        framework,
        away: server.auto_placed && server.machine_id.is_none(),
        platform: platform.as_ref().map(PlatformView::from),
        alternatives,
        max_upload: MAX_UPLOAD,
        max_part: MAX_PART as u64,
    })
}

/// The server `id` as the target of a plugin operation, if the viewer may manage its files.
pub async fn target_of(ctx: &Ctx, id: &str) -> Result<Target> {
    Ok(place_of(ctx, id).await?.target)
}

/// As `target_of`, with what it takes to talk to the running game too.
pub async fn place_of(ctx: &Ctx, id: &str) -> Result<Place> {
    let server = server_for(ctx, id, Capability::ServerFiles).await?;
    let target = ctx.state::<Plugins>().service.target(&server, &ctx.state::<Machines>().service).await?;
    Ok(Place { server, target, actor: current_user(ctx)?.name })
}

pub struct Place {
    pub server: Server,
    pub target: Target,
    actor: String,
}

impl Place {
    pub fn framework<'a>(&'a self, ctx: &'a Ctx) -> Framework<'a> {
        Framework {
            servers: &ctx.state::<Servers>().service,
            machines: &ctx.state::<Machines>().service,
            server: &self.server,
            software: self.target.platform.software,
            actor: &self.actor,
        }
    }

    /// Brings a change to the plugin in `file` into the running game where that works, and says when it applies.
    pub async fn applied(&self, ctx: &Ctx, file: &str, change: Live) -> Result<Notice> {
        let message = if !self.target.platform.software.is_rust() {
            "Saved; restart the server to apply."
        } else if self.framework(ctx).apply(file, change).await? {
            "Saved; the running server takes it now."
        } else {
            "Saved; it applies when the server starts."
        };
        Ok(Notice { message: message.into() })
    }
}
