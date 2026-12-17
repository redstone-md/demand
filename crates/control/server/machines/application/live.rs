//! Machines connected to this process's gateway, with their latest heartbeat. Kept in memory: a
//! connection exists only while its stream is open.

use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use tokio::sync::oneshot;

/// What a connected machine last reported.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LiveStatus {
    /// Unix seconds when this connection opened.
    pub since: i64,
    /// False until the first heartbeat of this connection.
    pub reported: bool,
    pub memory_available_bytes: u64,
    pub disk_available_bytes: u64,
    pub load: f32,
}

struct Entry {
    serial: u64,
    status: LiveStatus,
    kick: oneshot::Sender<()>,
}

#[derive(Default)]
pub struct Live {
    entries: Mutex<HashMap<String, Entry>>,
    serials: AtomicU64,
}

/// One connection's handle: its serial tells it apart from a newer connection of the same machine.
pub struct Attached {
    pub serial: u64,
    /// Fires when the machine is removed or connects again elsewhere.
    pub kicked: oneshot::Receiver<()>,
}

impl Live {
    /// Registers a connection of machine `id`, closing an older one.
    pub fn attach(&self, id: &str, since: i64) -> Attached {
        let serial = self.serials.fetch_add(1, Ordering::Relaxed);
        let (kick, kicked) = oneshot::channel();
        let status = LiveStatus { since, ..LiveStatus::default() };
        let old = self.lock().insert(id.to_owned(), Entry { serial, status, kick });
        if let Some(old) = old {
            let _ = old.kick.send(());
        }
        Attached { serial, kicked }
    }

    pub fn report(&self, id: &str, serial: u64, update: impl FnOnce(&mut LiveStatus)) {
        if let Some(entry) = self.lock().get_mut(id).filter(|entry| entry.serial == serial) {
            update(&mut entry.status);
        }
    }

    /// Forgets connection `serial`; false when a newer connection already replaced it.
    pub fn detach(&self, id: &str, serial: u64) -> bool {
        let mut entries = self.lock();
        if entries.get(id).is_some_and(|entry| entry.serial == serial) {
            entries.remove(id);
            return true;
        }
        false
    }

    /// Closes the machine's connection, if it has one.
    pub fn kick(&self, id: &str) {
        if let Some(entry) = self.lock().remove(id) {
            let _ = entry.kick.send(());
        }
    }

    /// Closes every connection, so a stopping server does not wait for agents to hang up.
    pub fn kick_all(&self) {
        for (_, entry) in self.lock().drain() {
            let _ = entry.kick.send(());
        }
    }

    pub fn status(&self, id: &str) -> Option<LiveStatus> {
        self.lock().get(id).map(|entry| entry.status)
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<String, Entry>> {
        self.entries.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}
