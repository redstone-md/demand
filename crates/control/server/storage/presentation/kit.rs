//! Recovery kit downloads: a JSON file per storage target or per server, for restoring without Demand.

use voltrs::prelude::*;

use super::backups::backup_server;
use crate::auth::presentation::guards::{current_user, signed_in};
use crate::servers::Servers;
use crate::storage::Storage;
use crate::storage::application::{KitServer, RecoveryKit};

/// Every server that backs up to the target and that the viewer may see.
#[get("/api/storage/[id]/recovery-kit", guard = signed_in)]
async fn target_kit(ctx: Ctx) -> Result<Response> {
    let viewer = current_user(&ctx)?;
    let storage = ctx.state::<Storage>().service()?;
    let target = storage.target(&viewer, ctx.param("id").unwrap_or_default()).await?;
    let servers = &ctx.state::<Servers>().service;
    let mut kit_servers = Vec::new();
    for id in storage.servers_using(&target.id).await? {
        // Only a server the viewer may not see is left out; a failed read fails the download, since a kit
        // silently missing a repository would be found out only when it is needed.
        match servers.visible(&viewer, &id).await {
            Ok(server) => kit_servers.push(KitServer { id: server.id, name: server.name }),
            Err(error) if error.status() == StatusCode::NOT_FOUND => {}
            Err(error) => return Err(error),
        }
    }
    let kit = storage.recovery_kit(&target, &kit_servers).await?;
    Ok(download(&kit, &target.name))
}

#[get("/api/servers/[id]/recovery-kit", guard = signed_in)]
async fn server_kit(ctx: Ctx) -> Result<Response> {
    let viewer = current_user(&ctx)?;
    let id = ctx.param("id").unwrap_or_default();
    let server = backup_server(&ctx, id).await?;
    let name = ctx.state::<Servers>().service.visible(&viewer, id).await?.name;
    let storage = ctx.state::<Storage>().service()?;
    let target_id = storage.policy(&server.id).await?.and_then(|policy| policy.target_id);
    let target_id = target_id.ok_or_else(|| Error::bad_request("Choose a storage for this server's backups first."))?;
    let target = storage.target(&viewer, &target_id).await?;
    let kit = storage.recovery_kit(&target, &[KitServer { id: server.id, name: name.clone() }]).await?;
    Ok(download(&kit, &name))
}

/// The kit as a file download; it holds passwords, so no cache may keep it.
fn download(kit: &RecoveryKit, name: &str) -> Response {
    let slug: String = name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' })
        .collect::<String>()
        .trim_matches('-')
        .to_owned();
    let mut response = Response::json(kit);
    response.set_header("content-disposition", &format!("attachment; filename=\"demand-recovery-kit-{slug}.json\""));
    response.set_header("cache-control", "no-store");
    response
}
