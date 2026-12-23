//! Machines connected to this process's gateway, with their latest heartbeat. Kept in memory: a
//! connection exists only while its stream is open.

mod features;
mod players;

pub use players::OnlineServer;

use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use demand_protocol::v1::{ControlMessage, PlayerQuery, control_message};
use tokio::sync::{mpsc, oneshot};
use tonic::Status;

use crate::app::now_ms;
use crate::machines::application::console::{ConsoleLog, ConsoleSlice};
use crate::machines::domain::{
    BridgeTraffic, ConsoleEvent, ConsoleLine, MachineFacts, Players, ProcessUsage, RunPhase, Sample, ServerRun,
};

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
    /// Present on machines that serve a bridge.
    pub bridge_traffic: Option<BridgeTraffic>,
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
    /// The address this connection came from, as the gateway saw it: the machine's public address unless
    /// it shares a private network with the control plane.
    pub address: Option<IpAddr>,
}

impl LiveStatus {
    /// The machine's memory, as its agent reported when it connected.
    pub fn memory_total(&self) -> u64 {
        self.memory_total
    }

    /// The size of the machine's disk; 0 when its agent cannot tell.
    pub fn disk_total(&self) -> u64 {
        self.disk_total
    }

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
    /// What each server printed, as the agent sent it on this connection.
    consoles: HashMap<String, ConsoleLog>,
    /// Unix milliseconds when each online server came online, as this connection saw it.
    online_since: HashMap<String, i64>,
    /// Who plays on each online server, as the agent last counted.
    players: HashMap<String, Players>,
    /// The player queries this agent can run; empty for one too old to say.
    player_queries: Vec<PlayerQuery>,
    /// Unix milliseconds of the agent's last message on this connection.
    contact_at: Option<i64>,
    /// `Feature`s the agent announced; empty from agents older than the field.
    features: Vec<i32>,
}

#[derive(Default)]
pub struct Live {
    entries: Mutex<HashMap<String, Entry>>,
    /// Commands for machines being woken, sent when their agent connects.
    queued: Mutex<HashMap<String, Vec<ControlMessage>>>,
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
    pub fn attach(
        &self,
        id: &str,
        since: i64,
        facts: &MachineFacts,
        address: Option<IpAddr>,
        outbound: Outbound,
    ) -> Attached {
        let serial = self.serials.fetch_add(1, Ordering::Relaxed);
        let (kick, kicked) = oneshot::channel();
        let (memory_total, disk_total) = (facts.memory_bytes, facts.disk_bytes);
        let status = LiveStatus { since, memory_total, disk_total, last: None, address };
        let old = self.lock().insert(
            id.to_owned(),
            Entry {
                serial,
                status,
                kick,
                outbound,
                servers: HashMap::new(),
                consoles: HashMap::new(),
                online_since: HashMap::new(),
                players: HashMap::new(),
                player_queries: Vec::new(),
                contact_at: None,
                features: Vec::new(),
            },
        );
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
        entry.contact_at = Some(now_ms());
        entry.status.last = Some(heartbeat);
        entry.status.sample()
    }

    /// Stores a server's phase reported on connection `serial`; `None` forgets the server. Returns the
    /// phase it replaced. A new phase is written to the server's console as a `system` line.
    pub fn server(&self, id: &str, serial: u64, server_id: &str, run: Option<ServerRun>) -> Option<ServerRun> {
        let mut entries = self.lock();
        let entry = entries.get_mut(id).filter(|entry| entry.serial == serial)?;
        let at = now_ms();
        entry.contact_at = Some(at);
        let Some(run) = run else {
            entry.consoles.remove(server_id);
            entry.online_since.remove(server_id);
            entry.players.remove(server_id);
            return entry.servers.remove(server_id);
        };
        let was = entry.servers.get(server_id).map_or(RunPhase::Offline, |before| before.phase);
        if was != run.phase {
            if let Some(event) = ConsoleEvent::of(run.phase) {
                let line = ConsoleLine::system(at, event, run.detail.clone(), None);
                entry.consoles.entry(server_id.to_owned()).or_default().push(line);
            }
            if run.phase == RunPhase::Online {
                entry.online_since.insert(server_id.to_owned(), at);
            } else {
                entry.online_since.remove(server_id);
                entry.players.remove(server_id);
            }
        }
        entry.servers.insert(server_id.to_owned(), run)
    }

    /// Adds console lines of a server, sent on connection `serial`.
    pub fn console_output(&self, id: &str, serial: u64, server_id: &str, lines: Vec<String>) {
        let mut entries = self.lock();
        // Only servers the agent reported, so an agent cannot make the control plane keep logs for any id.
        if let Some(entry) =
            entries.get_mut(id).filter(|entry| entry.serial == serial && entry.servers.contains_key(server_id))
        {
            let at = now_ms();
            entry.contact_at = Some(at);
            entry.consoles.entry(server_id.to_owned()).or_default().append(lines, at);
        }
    }

    /// Writes a line of the panel's own into the server's console on machine `id`, while it is connected.
    pub fn console_note(&self, id: &str, server_id: &str, line: ConsoleLine) {
        if let Some(entry) = self.lock().get_mut(id) {
            entry.consoles.entry(server_id.to_owned()).or_default().push(line);
        }
    }

    /// The server's console lines after `after`, a session and line number from an earlier slice; `None`
    /// while machine `id` is offline.
    pub fn console(&self, id: &str, server_id: &str, after: Option<(u64, u64)>) -> Option<ConsoleSlice> {
        let entries = self.lock();
        let entry = entries.get(id)?;
        let mut slice = match entry.consoles.get(server_id) {
            Some(log) => log.since(entry.serial, after),
            None => ConsoleLog::default().since(entry.serial, after),
        };
        slice.online_since = entry.online_since.get(server_id).copied();
        slice.contact_at = entry.contact_at;
        Some(slice)
    }

    /// The server's phase on machine `id`; `None` while the machine is offline. A connected machine that
    /// never reported the server has it stopped; a machine being woken for it has it waking.
    pub fn server_run(&self, id: &str, server_id: &str) -> Option<Option<ServerRun>> {
        if let Some(entry) = self.lock().get(id) {
            return Some(entry.servers.get(server_id).cloned());
        }
        let waking = self.queue().get(id).is_some_and(|queue| queue.iter().any(|message| starts(message, server_id)));
        waking.then(|| Some(ServerRun { phase: RunPhase::Waking, detail: String::new() }))
    }

    /// Whether anything runs, or waits to run, on machine `id`.
    pub fn busy(&self, id: &str) -> bool {
        let active = |run: &ServerRun| !matches!(run.phase, RunPhase::Offline | RunPhase::Failed);
        let running = self.lock().get(id).is_some_and(|entry| entry.servers.values().any(active));
        running || self.queue().get(id).is_some_and(|queue| !queue.is_empty())
    }

    /// Keeps `message` until machine `id` connects. A stop cancels the queued start of its server instead.
    pub fn enqueue(&self, id: &str, message: ControlMessage) {
        let mut queues = self.queue();
        let queue = queues.entry(id.to_owned()).or_default();
        if let Some(control_message::Body::StopServer(stop)) = &message.body {
            queue.retain(|queued| !starts(queued, &stop.id));
            return;
        }
        queue.push(message);
    }

    /// The commands kept for machine `id`, in order; they are forgotten.
    pub fn take_queued(&self, id: &str) -> Vec<ControlMessage> {
        self.queue().remove(id).unwrap_or_default()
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
        self.queue().remove(id);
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

    fn queue(&self) -> std::sync::MutexGuard<'_, HashMap<String, Vec<ControlMessage>>> {
        self.queued.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

fn starts(message: &ControlMessage, server_id: &str) -> bool {
    matches!(&message.body, Some(control_message::Body::StartServer(start))
        if start.spec.as_ref().is_some_and(|spec| spec.id == server_id))
}
