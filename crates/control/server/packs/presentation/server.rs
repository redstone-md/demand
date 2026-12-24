//! The pack of an existing server: what is installed and whether something newer is out.

use voltrs::prelude::*;

use crate::access::domain::Capability;
use crate::auth::presentation::guards::{current_actor, signed_in};
use crate::machines::Machines;
use crate::machines::domain::RunPhase;
use crate::packs::Packs;
use crate::packs::domain::{Loader, PackSource, PackVersion, ServerPack};
use crate::servers::Servers;
use crate::servers::domain::Server;
use crate::servers::presentation::access::server_for;
use crate::storage::Storage;

#[model]
pub struct ServerPackId {
    pub id: String,
}

#[model]
pub struct ServerPackView {
    source: PackSource,
    project: String,
    version: String,
    title: String,
    version_name: String,
    /// `None` when the pack brought its own.
    loader: Option<Loader>,
    loader_version: String,
    game_version: String,
    /// False until a start has installed this version.
    installed: bool,
    can_change: bool,
}

/// What the source says about the server's pack now.
#[model]
pub struct ServerPackNews {
    icon: Option<String>,
    url: String,
    /// A newer version for the same game and loader.
    latest: Option<PackVersion>,
    /// Whether a snapshot can be taken before an update: the server has a backup target the viewer may use.
    can_snapshot: bool,
}

impl ServerPackView {
    /// The pack `server` was made from; `None` for other servers.
    pub async fn of(ctx: &Ctx, server: &Server, can_change: bool) -> Result<Option<Self>> {
        let packs = ctx.state::<Packs>().service();
        let Some(pack) = packs.of_server(&server.id).await? else { return Ok(None) };
        let run = ctx.state::<Servers>().service.run(server, &ctx.state::<Machines>().service).await?;
        let past = |phase| matches!(phase, RunPhase::Starting | RunPhase::Online | RunPhase::Stopping);
        let running = packs.starts(&server.id, &pack.version) && run.is_some_and(|run| past(run.phase));
        let installed = pack.installed_on.is_some() || running;
        Ok(Some(Self::new(pack, installed, can_change)))
    }

    fn new(pack: ServerPack, installed: bool, can_change: bool) -> Self {
        Self {
            loader: pack.loader(),
            source: pack.source,
            project: pack.project,
            version: pack.version,
            title: pack.title,
            version_name: pack.version_name,
            loader_version: pack.runtime.loader_version,
            game_version: pack.runtime.game_version,
            installed,
            can_change,
        }
    }
}

/// Whether the server's pack has a newer version.
#[action(guard = signed_in)]
async fn check_server_pack(ctx: Ctx, input: ServerPackId) -> Result<ServerPackNews> {
    let server = server_for(&ctx, &input.id, Capability::ServerView).await?;
    let packs = ctx.state::<Packs>().service();
    let pack = packs.of_server(&server.id).await?.ok_or_else(Error::not_found)?;
    let (details, latest) = tokio::try_join!(packs.card(pack.source, &pack.project), packs.update_for(&pack))?;
    let allowed = current_actor(&ctx)?.can(&server.owner_id, Capability::ServerBackups, Some(&server.id));
    let can_snapshot = match &ctx.state::<Storage>().service {
        Some(storage) if allowed => storage.has_target(&server.id).await?,
        _ => false,
    };
    Ok(ServerPackNews { icon: details.icon, url: details.url, latest, can_snapshot })
}
