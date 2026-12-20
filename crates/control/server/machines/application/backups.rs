//! Backup requests to agents. Unlike file requests they run for minutes and answer many times: progress,
//! then one result, which ends the stream.

use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use demand_protocol::v1::{BackupRequest, BackupToken, BackupUpdate, ControlMessage, backup_update, control_message};
use tokio::sync::mpsc;
use voltrs::{Error, Result};

use super::{MachineService, OFFLINE};

/// What an agent sends for one backup request.
pub struct BackupStream {
    /// The request's id, for [`MachineService::backup_token`].
    pub id: u64,
    updates: mpsc::UnboundedReceiver<backup_update::Body>,
}

impl BackupStream {
    /// The next update; `None` once the machine disconnected.
    pub async fn recv(&mut self) -> Option<backup_update::Body> {
        self.updates.recv().await
    }
}

struct Open {
    machine_id: String,
    updates: mpsc::UnboundedSender<backup_update::Body>,
}

#[derive(Default)]
pub struct BackupStreams {
    next: AtomicU64,
    open: Mutex<HashMap<u64, Open>>,
}

impl BackupStreams {
    /// Ends the streams of a machine whose connection ended.
    pub(super) fn abandon(&self, machine_id: &str) {
        self.lock().retain(|_, open| open.machine_id != machine_id);
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<u64, Open>> {
        self.open.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

impl MachineService {
    /// Sends a backup request to machine `machine_id`'s agent; its updates come on the returned stream.
    pub async fn backup(&self, machine_id: &str, mut request: BackupRequest) -> Result<BackupStream> {
        let outbound = self.live.outbound(machine_id).ok_or_else(|| Error::bad_request(OFFLINE))?;
        let (updates, receiver) = mpsc::unbounded_channel();
        request.request_id = self.backups.next.fetch_add(1, Ordering::Relaxed);
        let id = request.request_id;
        self.backups.lock().insert(id, Open { machine_id: machine_id.to_owned(), updates });
        let message = ControlMessage { body: Some(control_message::Body::BackupRequest(request)) };
        if outbound.send(Ok(message)).await.is_err() {
            self.backups.lock().remove(&id);
            return Err(Error::bad_request(OFFLINE));
        }
        Ok(BackupStream { id, updates: receiver })
    }

    /// Sends a fresh drive token for open request `request_id`. A machine that went offline just misses it:
    /// its job ends with the connection anyway.
    pub async fn backup_token(&self, machine_id: &str, request_id: u64, access_token: String) {
        let Some(outbound) = self.live.outbound(machine_id) else { return };
        let token = BackupToken { request_id, access_token };
        let _ = outbound.send(Ok(ControlMessage { body: Some(control_message::Body::BackupToken(token)) })).await;
    }

    /// Hands an update to its request's stream. Updates from another machine than the one asked are dropped.
    pub fn backup_answered(&self, machine_id: &str, update: BackupUpdate) {
        let Some(body) = update.body else { return };
        let mut open = self.backups.lock();
        let Some(stream) = open.get(&update.request_id).filter(|stream| stream.machine_id == machine_id) else {
            return;
        };
        let last = !matches!(body, backup_update::Body::Progress(_));
        if stream.updates.send(body).is_err() || last {
            open.remove(&update.request_id);
        }
    }
}
