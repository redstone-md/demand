//! The snapshots of each server, as its agent last listed them. They are kept so the Backups tab can show
//! them while a cloud machine sleeps; jobs and the refresh button read them again.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use demand_protocol::v1::{BackupRequest, ListSnapshots, SnapshotInfo, backup_request, backup_update};
use moka::sync::Cache;
use voltrs::prelude::*;

use super::{BackupServer, StorageService};

const LIST_TIMEOUT: Duration = Duration::from_secs(60);

#[model]
#[derive(Clone, Debug)]
pub struct SnapshotView {
    /// The full id, lowercase hex.
    pub id: String,
    /// Unix seconds.
    pub time: i64,
    pub files: u64,
    pub bytes: u64,
    /// New data it added to the repository, after deduplication and compression.
    pub added_bytes: u64,
    /// Taken after a crash: its files may be half written.
    pub after_crash: bool,
}

impl From<SnapshotInfo> for SnapshotView {
    fn from(info: SnapshotInfo) -> Self {
        Self {
            id: info.id,
            time: info.time,
            files: info.files,
            bytes: info.bytes,
            added_bytes: info.added_bytes,
            after_crash: info.after_crash,
        }
    }
}

pub struct Known {
    pub(super) lists: Cache<String, Vec<SnapshotView>>,
    /// Numbers each list request in the order it was sent.
    tickets: AtomicU64,
    /// Per server, the ticket of the list last recorded. Held while recording: a list can run beside a job,
    /// and an older answer that arrives late must not replace a newer repository size.
    recorded: tokio::sync::Mutex<HashMap<String, u64>>,
}

impl Default for Known {
    fn default() -> Self {
        Self {
            lists: Cache::builder().max_capacity(10_000).time_to_idle(Duration::from_secs(7 * 24 * 3600)).build(),
            tickets: AtomicU64::new(0),
            recorded: tokio::sync::Mutex::default(),
        }
    }
}

impl Known {
    pub fn forget(&self, server_id: &str) {
        self.lists.invalidate(server_id);
    }

    /// The most any known snapshot of the server added: an estimate of what the next one needs.
    pub fn largest_addition(&self, server_id: &str) -> Option<u64> {
        self.lists.get(server_id)?.iter().map(|snapshot| snapshot.added_bytes).max()
    }
}

impl StorageService {
    /// The server's snapshots, newest first: the kept list, or the agent's answer when there is none yet or
    /// `fresh` asks for it. `None` when it is not known and the machine cannot be asked.
    pub async fn snapshots(&self, server: &BackupServer, fresh: bool) -> Result<Option<Vec<SnapshotView>>> {
        if !fresh && let Some(known) = self.snapshots.lists.get(&server.id) {
            return Ok(Some(known));
        }
        let has_target = self.policy(&server.id).await?.is_some_and(|policy| policy.target_id.is_some());
        let Some(machine_id) = server.machine_id.as_deref().filter(|_| has_target) else { return Ok(Some(Vec::new())) };
        if self.fleet()?.live().outbound(machine_id).is_none() {
            return if fresh { Err(Error::bad_request(crate::machines::application::OFFLINE)) } else { Ok(None) };
        }
        self.refresh(&server.id, machine_id).await.map(Some)
    }

    /// Asks the agent for the list and keeps it.
    pub(super) async fn refresh(&self, server_id: &str, machine_id: &str) -> Result<Vec<SnapshotView>> {
        let policy = self.policy(server_id).await?.ok_or_else(Error::not_found)?;
        let target =
            self.targets.get(policy.target_id.as_deref().unwrap_or_default()).await?.ok_or_else(Error::not_found)?;
        let request = BackupRequest {
            request_id: 0,
            server_id: server_id.to_owned(),
            repository: Some(self.repository(&target, server_id, self.sealer.open(&policy.sealed_password)?).await?),
            op: Some(backup_request::Op::List(ListSnapshots {})),
        };
        let ticket = self.snapshots.tickets.fetch_add(1, Ordering::Relaxed) + 1;
        let mut stream = self.fleet()?.backup(machine_id, request).await?;
        let answer = tokio::time::timeout(LIST_TIMEOUT, async {
            while let Some(body) = stream.recv().await {
                match body {
                    backup_update::Body::Snapshots(list) => return Ok(list),
                    backup_update::Body::Error(error) => return Err(Error::bad_request(error)),
                    _ => {}
                }
            }
            Err(Error::bad_request("The machine disconnected while listing snapshots."))
        });
        let answer = answer.await.map_err(|_| Error::bad_request("Listing snapshots took too long; try again."))??;
        let list: Vec<SnapshotView> = answer.snapshots.iter().cloned().map(SnapshotView::from).collect();
        let mut recorded = self.snapshots.recorded.lock().await;
        if recorded.get(server_id).is_some_and(|last| *last > ticket) {
            // A newer list is already recorded; this one is stale, so its numbers are not kept.
            return Ok(self.snapshots.lists.get(server_id).unwrap_or(list));
        }
        self.record(&target, server_id, machine_id, &answer).await?;
        // An empty list can be a share that is not mounted, which says nothing about the snapshots.
        if !list.is_empty() {
            let ids: Vec<String> = list.iter().map(|snapshot| snapshot.id.clone()).collect();
            self.checks.retain(server_id, &ids).await?;
        }
        self.snapshots.lists.insert(server_id.to_owned(), list.clone());
        recorded.insert(server_id.to_owned(), ticket);
        Ok(list)
    }
}
