//! Local game ports that expect a PROXY protocol header. The idle check's status ping reads it: a game that
//! enforces the protocol, as Paper and Velocity do once it is on, drops a connection without a header.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

/// Shared by the bridge, the links to bridges and the player counter. Each source replaces its own ports.
#[derive(Clone, Default)]
pub struct ProxiedPorts {
    by_source: Arc<Mutex<HashMap<&'static str, HashSet<u16>>>>,
}

impl ProxiedPorts {
    /// Sets the ports `source` knows of, replacing what it set before.
    pub fn set(&self, source: &'static str, ports: HashSet<u16>) {
        self.lock().insert(source, ports);
    }

    /// Whether the game on `port` wants a header before anything else.
    pub fn contains(&self, port: u16) -> bool {
        self.lock().values().any(|ports| ports.contains(&port))
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<&'static str, HashSet<u16>>> {
        self.by_source.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}
