//! Room promised to running backups in Demand storage. Usage is recorded only after a job lists its
//! repository again, so without this two servers of one account could both pass the quota check against the
//! same free space and together overrun it.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

/// Bytes held per managed target by admitted jobs that have not ended yet.
#[derive(Default)]
pub struct Reservations {
    /// Held across a check and its reservation, so checks of concurrent jobs see each other's estimates.
    admission: tokio::sync::Mutex<()>,
    held: Arc<Mutex<HashMap<String, u64>>>,
}

impl Reservations {
    /// Serializes admission; keep the guard until `reserve` has run.
    pub async fn admit(&self) -> tokio::sync::MutexGuard<'_, ()> {
        self.admission.lock().await
    }

    /// What running jobs on the target are expected to add.
    pub fn held(&self, target_id: &str) -> u64 {
        self.lock().get(target_id).copied().unwrap_or_default()
    }

    /// Holds `bytes` on the target until the returned reservation is dropped, when the job ends.
    pub fn reserve(&self, target_id: &str, bytes: u64) -> Reservation {
        *self.lock().entry(target_id.to_owned()).or_default() += bytes;
        Reservation { held: self.held.clone(), target_id: target_id.to_owned(), bytes }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<String, u64>> {
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Releases its bytes when dropped.
#[derive(Debug)]
pub struct Reservation {
    held: Arc<Mutex<HashMap<String, u64>>>,
    target_id: String,
    bytes: u64,
}

impl Drop for Reservation {
    fn drop(&mut self) {
        let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(total) = held.get_mut(&self.target_id) {
            *total = total.saturating_sub(self.bytes);
            if *total == 0 {
                held.remove(&self.target_id);
            }
        }
    }
}
