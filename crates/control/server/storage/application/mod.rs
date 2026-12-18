//! Use cases of storage: the owner's targets, each server's backup settings, and snapshot jobs that the
//! server's agent runs straight against the storage.

mod jobs;
mod observer;
mod policy;
pub mod runner;
mod snapshots;
mod targets;

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock, Weak};

use demand_protocol::v1::{BackupRepository, LocalLocation, S3Location, backup_repository};
use voltrs::{Error, Result};

pub use jobs::{BackupJob, BackupJobKind};
pub use policy::{MAX_KEEP, PolicyDraft};
pub use runner::JobRequest;
pub use snapshots::SnapshotView;
pub use targets::TargetDraft;

use crate::auth::domain::{Role, User};
use crate::clouds::application::Sealer;
use crate::machines::application::MachineService;
use crate::storage::domain::{PolicyRepository, StorageKind, StorageTarget, TargetRepository};

/// A server as backups see it.
#[derive(Clone, Debug)]
pub struct BackupServer {
    pub id: String,
    pub owner_id: String,
    pub machine_id: Option<String>,
}

pub struct StorageService {
    targets: Arc<dyn TargetRepository>,
    policies: Arc<dyn PolicyRepository>,
    sealer: Sealer,
    /// Set at start, once the machines module exists.
    fleet: OnceLock<Arc<MachineService>>,
    jobs: jobs::Jobs,
    /// One job runs per server at a time.
    queues: Mutex<HashMap<String, Arc<tokio::sync::Mutex<()>>>>,
    snapshots: snapshots::Known,
    me: Weak<StorageService>,
}

impl StorageService {
    pub fn new(targets: Arc<dyn TargetRepository>, policies: Arc<dyn PolicyRepository>, sealer: Sealer) -> Arc<Self> {
        Arc::new_cyclic(|me| Self {
            targets,
            policies,
            sealer,
            fleet: OnceLock::new(),
            jobs: jobs::Jobs::default(),
            queues: Mutex::default(),
            snapshots: snapshots::Known::default(),
            me: me.clone(),
        })
    }

    /// Connects to the machines, and starts watching for stopped servers.
    pub fn attach(self: &Arc<Self>, fleet: Arc<MachineService>) {
        fleet.set_stop_observer(self.clone());
        let _ = self.fleet.set(fleet);
    }

    fn fleet(&self) -> Result<&Arc<MachineService>> {
        self.fleet.get().ok_or_else(|| Error::internal("backups are not ready yet"))
    }

    /// The target if the viewer may use it.
    pub async fn target(&self, viewer: &User, id: &str) -> Result<StorageTarget> {
        match self.targets.get(id).await? {
            Some(target) if viewer.id == target.owner_id || viewer.role == Role::Admin => Ok(target),
            _ => Err(Error::not_found()),
        }
    }

    /// Where the repository of `server_id` lives in `target`; an empty id names the target's own folder.
    fn repository(&self, target: &StorageTarget, server_id: &str, password: String) -> Result<BackupRepository> {
        let secret = target.sealed_secret.as_deref().map(|sealed| self.sealer.open(sealed)).transpose()?;
        let settings = &target.settings;
        let location = match target.kind {
            StorageKind::S3 => backup_repository::Location::S3(S3Location {
                endpoint: settings.endpoint.clone(),
                region: settings.region.clone(),
                bucket: settings.bucket.clone(),
                root: join(&settings.prefix, server_id),
                access_key_id: settings.access_key_id.clone(),
                secret_access_key: secret.unwrap_or_default(),
            }),
            StorageKind::Local => {
                backup_repository::Location::Local(LocalLocation { path: join(&settings.path, server_id) })
            }
        };
        Ok(BackupRepository { password, location: Some(location) })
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
