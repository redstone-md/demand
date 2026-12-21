//! The Backups tab of a server: its settings form, and the snapshots of its repository.

use voltrs::prelude::*;

use super::views::{BackupSettingsView, TargetView};
use crate::access::domain::Capability;
use crate::app::Notice;
use crate::auth::presentation::guards::signed_in;
use crate::machines::Machines;
use crate::servers::Servers;
use crate::servers::presentation::access::server_for;
use crate::servers::presentation::pages::{ServerDetailPage, detail};
use crate::storage::Storage;
use crate::storage::application::{BackupServer, MAX_KEEP, PolicyDraft, SnapshotView};
use crate::storage::domain::StorageKind;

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
    pub target_id: Option<String>,
    pub keep_snapshots: Option<String>,
    /// A checkbox: present when on.
    pub after_stop: Option<String>,
}

#[model]
pub struct ListServerSnapshots {
    pub id: String,
    pub fresh: Option<bool>,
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
    let detail = detail(&ctx, Capability::ServerBackups).await?;
    let server = backup_server(&ctx, ctx.param("id").unwrap_or_default()).await?;
    let storage = ctx.state::<Storage>().service()?;
    let policy = storage.policy(&server.id).await?;
    let fresh = policy.is_none();
    let mut settings = BackupSettingsView::from(policy);
    let mut targets = Vec::new();
    for target in storage.targets(&server.owner_id).await? {
        let space = match target.id == settings.target_id {
            true => Some(storage.space(&target, server.machine_id.as_deref()).await?),
            false => None,
        };
        targets.push(TargetView::new(target, space));
    }
    // A server never configured is offered Demand storage, which every account has when the instance offers it.
    if let Some(managed) = targets.iter().find(|target| fresh && target.kind == StorageKind::Managed) {
        settings.target_id = managed.id.clone();
    }
    Ok(BackupsPage { detail, settings, targets, max_keep: MAX_KEEP })
}

#[action(guard = signed_in)]
async fn save_server_backups(ctx: Ctx, input: SaveServerBackups) -> Result<Notice> {
    let server = backup_server(&ctx, &input.id).await?;
    let draft = PolicyDraft {
        target_id: input.target_id.unwrap_or_default(),
        keep_snapshots: input.keep_snapshots.unwrap_or_default(),
        after_stop: input.after_stop.is_some_and(|value| value != "off" && value != "false"),
    };
    ctx.state::<Storage>().service()?.save_policy(&server, draft).await?;
    ctx.revalidate_path(&format!("/servers/{}/backups", server.id));
    Ok(Notice { message: "Saved.".into() })
}

#[action(guard = signed_in)]
async fn list_server_snapshots(ctx: Ctx, input: ListServerSnapshots) -> Result<ServerSnapshots> {
    let server = backup_server(&ctx, &input.id).await?;
    let snapshots = ctx.state::<Storage>().service()?.snapshots(&server, input.fresh.unwrap_or(false)).await?;
    Ok(ServerSnapshots { snapshots })
}

#[action(guard = signed_in)]
async fn server_backup_password(ctx: Ctx, input: super::jobs::BackupServerId) -> Result<BackupPassword> {
    let server = backup_server(&ctx, &input.id).await?;
    let password = ctx.state::<Storage>().service()?.password(&server.id).await?;
    Ok(BackupPassword { password })
}

/// The server `id` if the viewer may manage its backups, as backups need it.
pub async fn backup_server(ctx: &Ctx, id: &str) -> Result<BackupServer> {
    let server = server_for(ctx, id, Capability::ServerBackups).await?;
    Ok(BackupServer { id: server.id, owner_id: server.owner_id, machine_id: server.machine_id })
}

/// Whether the server is stopped on a connected machine, as a snapshot or restore needs.
pub async fn stopped(ctx: &Ctx, id: &str) -> Result<bool> {
    let servers = &ctx.state::<Servers>().service;
    let server = server_for(ctx, id, Capability::ServerBackups).await?;
    let machines = &ctx.state::<Machines>().service;
    let connected = server.machine_id.as_deref().is_some_and(|machine| machines.live().outbound(machine).is_some());
    let run = servers.run(&server, machines).await?;
    Ok(connected
        && run.is_some_and(|run| {
            matches!(run.phase, crate::machines::domain::RunPhase::Offline | crate::machines::domain::RunPhase::Failed)
        }))
}
