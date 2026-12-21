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
    /// One write of the stored mark at a time, so an older one never lands last.
    writing: tokio::sync::Mutex<()>,
}

impl Changes {
    pub fn count(&self, server_id: &str) -> u64 {
        self.lock().get(server_id).copied().unwrap_or_default()
    }

    fn add(&self, server_id: &str) {
        *self.lock().entry(server_id.to_owned()).or_default() += 1;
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

    /// The server's files may differ from its latest snapshot from now on.
    pub fn changed(&self, server_id: &str) {
        self.changes.add(server_id);
        let (Some(me), server_id) = (self.me.upgrade(), server_id.to_owned()) else { return };
        tokio::spawn(async move {
            let _turn = me.changes.writing.lock().await;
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

    /// Marks the server saved after a snapshot, unless its files changed since `count` was read before it.
    pub(super) async fn snapshot_taken(&self, server_id: &str, count: u64) -> Result<()> {
        let _turn = self.changes.writing.lock().await;
        if self.changes.count(server_id) != count {
            return Ok(());
        }
        self.policies.set_saved(server_id, true).await
    }
}
