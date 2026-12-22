//! Steps of a copy asked of one machine. Like backups they run for minutes and answer with progress, then once
//! with a result, which ends the stream.

use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use demand_protocol::v1::{
    ControlMessage, CopyCommand, CopyDone, CopyUpdate, Feature, ServerHomes, SetAside, control_message, copy_command,
    copy_update,
};
use tokio::sync::mpsc;
use voltrs::{Error, Result};

use super::{MachineService, OFFLINE};

/// What an agent sends for one step.
pub struct CopyStream {
    updates: mpsc::UnboundedReceiver<copy_update::Body>,
}

impl CopyStream {
    /// The next update; `None` once the machine disconnected.
    pub async fn recv(&mut self) -> Option<copy_update::Body> {
        self.updates.recv().await
    }

    /// Waits for the result of a step whose progress nobody follows.
    pub async fn done(mut self) -> Result<CopyDone> {
        loop {
            match self.recv().await {
                Some(copy_update::Body::Progress(_)) => {}
                Some(copy_update::Body::Done(done)) => return Ok(done),
                Some(copy_update::Body::Error(message)) => return Err(Error::bad_request(message)),
                None => return Err(Error::bad_request(OFFLINE)),
            }
        }
    }
}

struct Open {
    machine_id: String,
    updates: mpsc::UnboundedSender<copy_update::Body>,
}

#[derive(Default)]
pub struct CopyStreams {
    next: AtomicU64,
    open: Mutex<HashMap<u64, Open>>,
}

impl CopyStreams {
    /// Ends the streams of a machine whose connection ended.
    pub(super) fn abandon(&self, machine_id: &str) {
        self.lock().retain(|_, open| open.machine_id != machine_id);
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<u64, Open>> {
        self.open.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

impl MachineService {
    /// Whether machine `id` is connected and its agent moves servers by itself.
    pub fn copies(&self, id: &str) -> bool {
        self.live.features(id).is_some_and(|features| features.contains(&Feature::Copies.into()))
    }

    /// Asks machine `machine_id`'s agent for one step on server `server_id`.
    pub async fn copy_step(&self, machine_id: &str, server_id: &str, op: copy_command::Op) -> Result<CopyStream> {
        let outbound = self.live.outbound(machine_id).ok_or_else(|| Error::bad_request(OFFLINE))?;
        let (updates, receiver) = mpsc::unbounded_channel();
        let request_id = self.copies.next.fetch_add(1, Ordering::Relaxed);
        self.copies.lock().insert(request_id, Open { machine_id: machine_id.to_owned(), updates });
        let command = CopyCommand { request_id, server_id: server_id.to_owned(), op: Some(op) };
        let message = ControlMessage { body: Some(control_message::Body::CopyCommand(command)) };
        if outbound.send(Ok(message)).await.is_err() {
            self.copies.lock().remove(&request_id);
            return Err(Error::bad_request(OFFLINE));
        }
        Ok(CopyStream { updates: receiver })
    }

    /// Hands an update to its step's stream. Updates from another machine than the one asked are dropped.
    pub fn copy_answered(&self, machine_id: &str, update: CopyUpdate) {
        let Some(body) = update.body else { return };
        let mut open = self.copies.lock();
        let Some(stream) = open.get(&update.request_id).filter(|stream| stream.machine_id == machine_id) else {
            return;
        };
        let last = !matches!(body, copy_update::Body::Progress(_));
        if stream.updates.send(body).is_err() || last {
            open.remove(&update.request_id);
        }
    }

    /// Tells machine `id` which servers live on it; one that is offline or too old hears nothing.
    pub async fn tell_homes(&self, id: &str, homes: ServerHomes) {
        if !self.copies(id) || homes.homes.is_empty() {
            return;
        }
        let message = ControlMessage { body: Some(control_message::Body::ServerHomes(homes)) };
        let _ = self.send(id, message).await;
    }

    /// Machine `id` set a server's data aside because the server lives elsewhere now.
    pub fn set_aside(&self, id: &str, aside: &SetAside) {
        for observer in self.agent_observers().iter() {
            observer.set_aside(id, aside);
        }
    }
}
