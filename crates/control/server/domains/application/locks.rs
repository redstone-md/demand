//! Who may change records at a time. Each server's changes run one at a time, so a save, a refresh and the
//! reconciler never write the same records twice; they hold the zones lock shared, and removing a zone
//! holds it alone, so no change runs against a zone that is being removed.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use tokio::sync::{OwnedMutexGuard, RwLock, RwLockReadGuard, RwLockWriteGuard};

#[derive(Default)]
pub(super) struct Locks {
    zones: RwLock<()>,
    servers: Mutex<HashMap<String, Arc<tokio::sync::Mutex<()>>>>,
}

/// Held while one server's records change.
pub(super) struct ServerGuard<'a> {
    _zones: RwLockReadGuard<'a, ()>,
    _server: OwnedMutexGuard<()>,
}

impl Locks {
    pub(super) async fn server(&self, server_id: &str) -> ServerGuard<'_> {
        let zones = self.zones.read().await;
        let lock = {
            let mut servers = self.servers.lock().unwrap_or_else(PoisonError::into_inner);
            servers.entry(server_id.to_owned()).or_default().clone()
        };
        ServerGuard { _zones: zones, _server: lock.lock_owned().await }
    }

    /// Waits for every server's change to end and keeps new ones out.
    pub(super) async fn zones(&self) -> RwLockWriteGuard<'_, ()> {
        self.zones.write().await
    }
}
