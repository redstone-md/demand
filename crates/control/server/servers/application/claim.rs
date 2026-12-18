//! Wakes in flight: one per server, held until the server is online or the wake failed.

use std::collections::HashSet;
use std::sync::{Arc, Mutex, PoisonError};

/// The servers whose machine is being placed, created, restored or started.
#[derive(Clone, Default)]
pub struct WakeClaims {
    held: Arc<Mutex<HashSet<String>>>,
}

impl WakeClaims {
    /// The claim on `server_id`, or `None` while another wake holds it.
    pub fn take(&self, server_id: &str) -> Option<WakeClaim> {
        let fresh = self.lock().insert(server_id.to_owned());
        fresh.then(|| WakeClaim { claims: self.clone(), server_id: server_id.to_owned() })
    }

    pub fn held(&self, server_id: &str) -> bool {
        self.lock().contains(server_id)
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashSet<String>> {
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Released when dropped, by the task that ran the wake.
pub struct WakeClaim {
    claims: WakeClaims,
    server_id: String,
}

impl Drop for WakeClaim {
    fn drop(&mut self) {
        self.claims.lock().remove(&self.server_id);
    }
}
