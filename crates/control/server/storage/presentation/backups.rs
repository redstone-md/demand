//! The Backups tab of a server: its settings form, and the snapshots of its repository.

use voltrs::prelude::*;

use super::views::{BackupSettingsView, TargetView};
use crate::app::Notice;
use crate::auth::presentation::guards::{current_user, signed_in};
use crate::machines::Machines;
use crate::servers::Servers;
use crate::servers::presentation::pages::{ServerDetailPage, detail};
use crate::storage::Storage;
use crate::storage::application::{BackupServer, MAX_KEEP, PolicyDraft, SnapshotView};

#[model]
struct BackupsPage {
    detail: ServerDetailPage,
    settings: BackupSettingsView,
    /// The server owner's storage.
    targets: Vec<TargetView>,
    max_keep: u32,
}

#[model]
pub struct SaveServerBackups {
    pub id: String,
    #[serde(default)]
    pub target_id: String,
    #[serde(default)]
    pub keep_snapshots: String,
    /// A checkbox: present when on.
    #[serde(default)]
    pub after_stop: Option<String>,
}

#[model]
pub struct ListServerSnapshots {
    pub id: String,
    #[serde(default)]
    pub fresh: bool,
}

#[model]
pub struct ServerSnapshots {
    /// `None` when they are not known yet and the machine is offline.
    pub snapshots: Option<Vec<SnapshotView>>,
}

#[model]
pub struct BackupPassword {
    pub password: String,
}

#[loader("/servers/[id]/backups", guard = signed_in)]
async fn backups(ctx: Ctx) -> Result<BackupsPage> {
    let detail = detail(&ctx).await?;
    let server = backup_server(&ctx, ctx.param("id").unwrap_or_default()).await?;
    let storage = ctx.state::<Storage>().service()?;
    let settings = BackupSettingsView::from(storage.policy(&server.id).await?);
    let targets = storage.targets(&server.owner_id).await?.into_iter().map(TargetView::from).collect();
    Ok(BackupsPage { detail, settings, targets, max_keep: MAX_KEEP })
}

#[action(guard = signed_in)]
async fn save_server_backups(ctx: Ctx, input: SaveServerBackups) -> Result<Notice> {
    let server = backup_server(&ctx, &input.id).await?;
    let draft = PolicyDraft {
        target_id: input.target_id,
        keep_snapshots: input.keep_snapshots,
        after_stop: input.after_stop.is_some_and(|value| value != "off" && value != "false"),
    };
    ctx.state::<Storage>().service()?.save_policy(&server, draft).await?;
    ctx.revalidate_path(&format!("/servers/{}/backups", server.id));
    Ok(Notice { message: "Saved.".into() })
}

#[action(guard = signed_in)]
async fn list_server_snapshots(ctx: Ctx, input: ListServerSnapshots) -> Result<ServerSnapshots> {
    let server = backup_server(&ctx, &input.id).await?;
    let snapshots = ctx.state::<Storage>().service()?.snapshots(&server, input.fresh).await?;
    Ok(ServerSnapshots { snapshots })
}

#[action(guard = signed_in)]
async fn server_backup_password(ctx: Ctx, input: super::jobs::BackupServerId) -> Result<BackupPassword> {
    let server = backup_server(&ctx, &input.id).await?;
    let password = ctx.state::<Storage>().service()?.password(&server.id).await?;
    Ok(BackupPassword { password })
}

/// The server `id` if the viewer may see it, as backups need it.
pub async fn backup_server(ctx: &Ctx, id: &str) -> Result<BackupServer> {
    let server = ctx.state::<Servers>().service.visible(&current_user(ctx)?, id).await?;
    Ok(BackupServer { id: server.id, owner_id: server.owner_id, machine_id: server.machine_id })
}

/// Whether the server is stopped on a connected machine, as a snapshot or restore needs.
pub async fn stopped(ctx: &Ctx, id: &str) -> Result<bool> {
    let servers = &ctx.state::<Servers>().service;
    let server = servers.visible(&current_user(ctx)?, id).await?;
    let machines = &ctx.state::<Machines>().service;
    let connected = server.machine_id.as_deref().is_some_and(|machine| machines.live().outbound(machine).is_some());
    let run = servers.run(&server, machines).await?;
    Ok(connected
        && run.is_some_and(|run| {
            matches!(run.phase, crate::machines::domain::RunPhase::Offline | crate::machines::domain::RunPhase::Failed)
        }))
}
