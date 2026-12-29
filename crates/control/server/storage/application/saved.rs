//! Whether a server's latest snapshot holds everything on its machine. Only then may the server start
//! elsewhere while that machine is offline: restoring anything older would lose what was played since.

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

use voltrs::{Result, log};

use super::StorageService;
use crate::machines::domain::RunPhase;

/// How many times each server's files changed since the control plane started, so a snapshot can tell whether
/// anything changed while it was taken.
#[derive(Default)]
pub struct Changes {
    counts: Mutex<HashMap<String, u64>>,
    /// One write of the stored mark at a time, with the count each server was last saved at, so that a late note
    /// of an older change does not undo it.
    writing: tokio::sync::Mutex<HashMap<String, u64>>,
}

impl Changes {
    pub fn count(&self, server_id: &str) -> u64 {
        self.lock().get(server_id).copied().unwrap_or_default()
    }

    fn add(&self, server_id: &str) -> u64 {
        let mut counts = self.lock();
        let count = counts.entry(server_id.to_owned()).or_default();
        *count += 1;
        *count
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<String, u64>> {
        self.counts.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl StorageService {
    /// Whether the latest snapshot holds everything on the server's machine.
    pub async fn is_saved(&self, server_id: &str) -> Result<bool> {
        Ok(self.has_target(server_id).await? && self.policies.saved(server_id).await?)
    }

    /// Whether nothing changed since a snapshot this process took, known at once: `is_saved` reads a mark that a
    /// change writes a moment later.
    pub async fn holds_all(&self, server_id: &str) -> bool {
        self.changes.writing.lock().await.get(server_id) == Some(&self.changes.count(server_id))
    }

    /// The server's files may differ from its latest snapshot from now on.
    pub fn changed(&self, server_id: &str) {
        let count = self.changes.add(server_id);
        let (Some(me), server_id) = (self.me.upgrade(), server_id.to_owned()) else { return };
        tokio::spawn(async move {
            let saved = me.changes.writing.lock().await;
            if saved.get(&server_id).is_some_and(|at| *at >= count) {
                return;
            }
            if let Err(error) = me.policies.set_saved(&server_id, false).await {
                log::error(&format!("server {server_id}: cannot note that its files changed: {}", error.message()));
            }
        });
    }

    /// Whether the server's machine is connected and does not run it.
    pub(super) fn stopped(&self, machine_id: &str, server_id: &str) -> Result<bool> {
        let run = self.fleet()?.live().server_run(machine_id, server_id);
        Ok(run.is_some_and(|run| run.is_none_or(|run| matches!(run.phase, RunPhase::Offline | RunPhase::Failed))))
    }

    /// Marks the server saved after its latest snapshot was taken or restored, unless its files changed since `count` was read before that.
    pub(super) async fn matches_latest(&self, server_id: &str, count: u64) -> Result<()> {
        let mut saved = self.changes.writing.lock().await;
        if self.changes.count(server_id) != count {
            return Ok(());
        }
        self.policies.set_saved(server_id, true).await?;
        saved.insert(server_id.to_owned(), count);
        Ok(())
    }
}
