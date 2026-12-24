//! Use cases of storage: the owner's targets, each server's backup settings, and snapshot jobs that the
//! server's agent runs straight against the storage.

mod access;
mod checks;
mod connect;
mod jobs;
mod kit;
mod managed;
mod observer;
mod ondemand;
mod policy;
mod purge;
mod reserve;
pub mod runner;
mod saved;
mod schedule;
mod snapshots;
mod space;
mod targets;
#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock, Weak};

use demand_protocol::v1::{BackupRepository, LocalLocation, OAuthLocation, S3Location, backup_repository};
use voltrs::{Error, Result};

pub use connect::DriveOption;
pub use jobs::{BackupJob, BackupJobKind};
pub use kit::{KitServer, RecoveryKit};
pub use observer::JobObserver;
pub use policy::{MAX_KEEP, PolicyDraft};
pub use purge::{PurgeBlock, StoredBackups};
pub use runner::JobRequest;
pub use schedule::CHECKS_EVERY;
pub use snapshots::SnapshotView;
pub use space::TargetSpace;
pub use targets::TargetDraft;

use crate::access::domain::{Actor, Capability};
use crate::clouds::application::Sealer;
use crate::jobs::application::JobService;
use crate::machines::application::MachineService;
use crate::notifications::{Event, Notifier, What};
use crate::servers::application::WakeClaims;
use crate::servers::domain::Server;
use crate::storage::config::{ManagedBucket, StorageConfig};
use crate::storage::domain::{
    CheckRepository, PolicyRepository, StorageKind, StorageTarget, TargetRepository, UsageRepository,
};
use crate::storage::oauth::DriveApps;
use crate::storage::sts::Issuer;

/// A server as backups see it.
#[derive(Clone, Debug)]
pub struct BackupServer {
    pub id: String,
    pub owner_id: String,
    pub machine_id: Option<String>,
}

impl BackupServer {
    pub fn of(server: &Server) -> Self {
        Self { id: server.id.clone(), owner_id: server.owner_id.clone(), machine_id: server.machine_id.clone() }
    }
}

/// Where the storage service keeps its records.
pub struct Stores {
    pub targets: Arc<dyn TargetRepository>,
    pub policies: Arc<dyn PolicyRepository>,
    pub usage: Arc<dyn UsageRepository>,
    pub checks: Arc<dyn CheckRepository>,
}

pub struct StorageService {
    targets: Arc<dyn TargetRepository>,
    policies: Arc<dyn PolicyRepository>,
    usage: Arc<dyn UsageRepository>,
    checks: Arc<dyn CheckRepository>,
    sealer: Sealer,
    drives: DriveApps,
    managed: Option<ManagedBucket>,
    /// Issues each account's keys to the managed bucket; set exactly when `managed` is.
    issuer: Option<Issuer>,
    access: access::Tokens,
    spaces: space::Known,
    /// Set at start, once the machines module exists.
    fleet: OnceLock<Arc<MachineService>>,
    jobs: jobs::Jobs,
    /// Servers that just stopped, until it is known whether a snapshot follows.
    deciding: WakeClaims,
    job_observer: OnceLock<Arc<dyn JobObserver>>,
    notifier: OnceLock<Arc<dyn Notifier>>,
    /// Where backups in progress are on record.
    pub(super) records: OnceLock<Arc<JobService>>,
    /// One job runs per server at a time.
    queues: Mutex<HashMap<String, Arc<tokio::sync::Mutex<()>>>>,
    snapshots: snapshots::Known,
    changes: saved::Changes,
    reservations: reserve::Reservations,
    /// Machines that check a backup; one at a time on each.
    checking: WakeClaims,
    /// Servers whose backup is not checked by itself for a while.
    resting: moka::sync::Cache<String, ()>,
    me: Weak<StorageService>,
}

impl StorageService {
    pub fn new(stores: Stores, sealer: Sealer, config: &StorageConfig, app_url: &str) -> Arc<Self> {
        Self::with_drives(stores, sealer, DriveApps::new(config.drives.clone(), app_url), config.managed.clone())
    }

    /// As `new`, with the drives' apps given; tests point them at a local token endpoint.
    pub fn with_drives(stores: Stores, sealer: Sealer, drives: DriveApps, managed: Option<ManagedBucket>) -> Arc<Self> {
        Arc::new_cyclic(|me| Self {
            targets: stores.targets,
            policies: stores.policies,
            usage: stores.usage,
            checks: stores.checks,
            sealer,
            drives,
            issuer: managed.as_ref().map(Issuer::new),
            managed,
            access: access::Tokens::default(),
            spaces: space::Known::default(),
            fleet: OnceLock::new(),
            jobs: jobs::Jobs::default(),
            deciding: WakeClaims::default(),
            job_observer: OnceLock::new(),
            notifier: OnceLock::new(),
            records: OnceLock::new(),
            queues: Mutex::default(),
            snapshots: snapshots::Known::default(),
            changes: saved::Changes::default(),
            reservations: reserve::Reservations::default(),
            checking: WakeClaims::default(),
            resting: moka::sync::Cache::builder().time_to_live(schedule::RETRY_AFTER).build(),
            me: me.clone(),
        })
    }

    /// Connects to the machines, and starts watching for stopped servers.
    pub fn attach(self: &Arc<Self>, fleet: Arc<MachineService>) {
        fleet.add_stop_observer(self.clone());
        let _ = self.fleet.set(fleet);
    }

    /// Keeps a record of backups in progress, so a restart of Demand does not lose them.
    pub fn set_records(&self, records: Arc<JobService>) {
        let _ = self.records.set(records);
    }

    /// Lets owners hear of backups that fail.
    pub fn set_notifier(&self, notifier: Arc<dyn Notifier>) {
        let _ = self.notifier.set(notifier);
    }

    /// Tells the server's owner that its files were not backed up.
    fn tell_failed(&self, server_id: &str, error: &Error) {
        if let Some(notifier) = self.notifier.get() {
            notifier.tell(Event::server(server_id, What::backup_failed(error)));
        }
    }

    fn fleet(&self) -> Result<&Arc<MachineService>> {
        self.fleet.get().ok_or_else(|| Error::internal("backups are not ready yet"))
    }

    /// The target if the actor may manage it.
    pub async fn target(&self, actor: &Actor, id: &str) -> Result<StorageTarget> {
        let target = self.targets.get(id).await?.ok_or_else(Error::not_found)?;
        actor.require(&target.owner_id, Capability::StorageManage, None)?;
        Ok(target)
    }

    /// A target as stored, for a server's recovery kit, whose access the caller checked on the server.
    pub async fn target_of_server(&self, server: &BackupServer, id: &str) -> Result<StorageTarget> {
        match self.targets.get(id).await? {
            Some(target) if target.owner_id == server.owner_id => Ok(target),
            _ => Err(Error::not_found()),
        }
    }

    /// Where the repository of `server_id` lives in `target`; an empty id names the target's own folder. A drive
    /// gets a fresh access token, never its refresh token.
    async fn repository(&self, target: &StorageTarget, server_id: &str, password: String) -> Result<BackupRepository> {
        let settings = &target.settings;
        let location = match target.kind {
            StorageKind::S3 => backup_repository::Location::S3(S3Location {
                endpoint: settings.endpoint.clone(),
                region: settings.region.clone(),
                bucket: settings.bucket.clone(),
                root: join(&settings.prefix, server_id),
                access_key_id: settings.access_key_id.clone(),
                secret_access_key: self.secret(target)?,
                session_token: String::new(),
            }),
            StorageKind::Local => {
                backup_repository::Location::Local(LocalLocation { path: join(&settings.path, server_id) })
            }
            StorageKind::Managed => backup_repository::Location::S3(self.managed_location(target, server_id).await?),
            drive => backup_repository::Location::Oauth(OAuthLocation {
                service: drive.as_str().to_owned(),
                root: join(&settings.prefix, server_id),
                access_token: self.access_token(target).await?,
            }),
        };
        Ok(BackupRepository { password, location: Some(location) })
    }

    fn secret(&self, target: &StorageTarget) -> Result<String> {
        let sealed = target.sealed_secret.as_deref().ok_or_else(|| Error::internal("the storage has no secret"))?;
        self.sealer.open(sealed)
    }

    fn queue(&self, server_id: &str) -> Arc<tokio::sync::Mutex<()>> {
        let mut queues = self.queues.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        queues.entry(server_id.to_owned()).or_default().clone()
    }
}

fn join(folder: &str, name: &str) -> String {
    let folder = folder.trim_end_matches('/');
    if name.is_empty() { folder.to_owned() } else { format!("{folder}/{name}") }
}

fn invalid(field: &str, message: &str) -> Error {
    Error::validation([(field, message.to_owned())])
}
