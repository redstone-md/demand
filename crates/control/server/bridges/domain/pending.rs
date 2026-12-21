//! Knocks that came while a server was stopping, backing up or restoring, or too soon after its last start: it
//! starts once that ends.

use std::collections::HashMap;
use std::sync::Mutex;

/// A knock older than this is forgotten: the player gave up, and a server nobody waits for should sleep.
const KEEP_MS: i64 = 15 * 60_000;

/// At most one waiting knock per server, in memory; times are Unix milliseconds.
#[derive(Default)]
pub struct PendingWakes {
    since: Mutex<HashMap<String, i64>>,
}

impl PendingWakes {
    /// Remembers a knock; one more by an impatient player keeps the server's wait alive.
    pub fn remember(&self, server_id: &str, now: i64) {
        self.lock().insert(server_id.to_owned(), now);
    }

    pub fn waits(&self, server_id: &str, now: i64) -> bool {
        self.lock().get(server_id).is_some_and(|since| now - since <= KEEP_MS)
    }

    /// Takes the server's knock, so it starts the server once; false when none waits any more.
    pub fn take(&self, server_id: &str, now: i64) -> bool {
        self.lock().remove(server_id).is_some_and(|since| now - since <= KEEP_MS)
    }

    pub fn forget(&self, server_id: &str) {
        self.lock().remove(server_id);
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<String, i64>> {
        self.since.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}
