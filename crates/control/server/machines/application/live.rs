//! Machines connected to this process's gateway, with their latest heartbeat. Kept in memory: a
//! connection exists only while its stream is open.

use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use demand_protocol::v1::ControlMessage;
use tokio::sync::{mpsc, oneshot};
use tonic::Status;

use crate::machines::domain::{MachineFacts, ProcessUsage, Sample, ServerRun};

/// One heartbeat's figures.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Heartbeat {
    pub memory_available_bytes: u64,
    pub disk_available_bytes: u64,
    /// Load average per CPU.
    pub load: f32,
    /// Share of all CPUs, 0 to 1.
    pub cpu: f32,
    pub processes: Vec<ProcessUsage>,
}

/// A connection and what its machine last reported.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LiveStatus {
    /// Unix seconds when this connection opened.
    pub since: i64,
    memory_total: u64,
    disk_total: u64,
    /// `None` until the first heartbeat of this connection.
    pub last: Option<Heartbeat>,
}

impl LiveStatus {
    /// The last heartbeat as used amounts, for the history.
    fn sample(&self) -> Option<Sample> {
        self.last.as_ref().map(|beat| Sample {
            cpu: beat.cpu,
            memory_used: self.memory_total.saturating_sub(beat.memory_available_bytes),
            disk_used: self.disk_total.saturating_sub(beat.disk_available_bytes),
        })
    }
}

/// What the gateway writes to a connected agent.
pub type Outbound = mpsc::Sender<Result<ControlMessage, Status>>;

struct Entry {
    serial: u64,
    status: LiveStatus,
    kick: oneshot::Sender<()>,
    outbound: Outbound,
    /// The servers this agent reported, by id; gone with the connection, since the agent repeats them.
    servers: HashMap<String, ServerRun>,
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
    pub fn attach(&self, id: &str, since: i64, facts: &MachineFacts, outbound: Outbound) -> Attached {
        let serial = self.serials.fetch_add(1, Ordering::Relaxed);
        let (kick, kicked) = oneshot::channel();
        let status = LiveStatus { since, memory_total: facts.memory_bytes, disk_total: facts.disk_bytes, last: None };
        let old = self.lock().insert(id.to_owned(), Entry { serial, status, kick, outbound, servers: HashMap::new() });
        if let Some(old) = old {
            let _ = old.kick.send(());
        }
        Attached { serial, kicked }
    }

    /// Stores a heartbeat of connection `serial` and returns it as a sample; `None` when a newer
    /// connection replaced this one.
    pub fn report(&self, id: &str, serial: u64, heartbeat: Heartbeat) -> Option<Sample> {
        let mut entries = self.lock();
        let entry = entries.get_mut(id).filter(|entry| entry.serial == serial)?;
        entry.status.last = Some(heartbeat);
        entry.status.sample()
    }

    /// Stores a server's phase reported on connection `serial`; `None` forgets the server.
    pub fn server(&self, id: &str, serial: u64, server_id: &str, run: Option<ServerRun>) {
        let mut entries = self.lock();
        let Some(entry) = entries.get_mut(id).filter(|entry| entry.serial == serial) else { return };
        match run {
            Some(run) => entry.servers.insert(server_id.to_owned(), run),
            None => entry.servers.remove(server_id),
        };
    }

    /// The server's phase on machine `id`; `None` while the machine is offline. A connected machine that
    /// never reported the server has it stopped.
    pub fn server_run(&self, id: &str, server_id: &str) -> Option<Option<ServerRun>> {
        self.lock().get(id).map(|entry| entry.servers.get(server_id).cloned())
    }

    /// The channel to machine `id`'s agent, while it is connected.
    pub fn outbound(&self, id: &str) -> Option<Outbound> {
        self.lock().get(id).map(|entry| entry.outbound.clone())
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
        self.lock().get(id).map(|entry| entry.status.clone())
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<String, Entry>> {
        self.entries.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}
