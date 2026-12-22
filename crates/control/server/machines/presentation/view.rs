//! What machine pages receive: no certificate fingerprints, live figures only while connected.

use voltrs::prelude::*;

use crate::app::now;
use crate::bridges::presentation::entrance::EntranceView;
use crate::machines::application::MachineState;
use crate::machines::domain::{BridgeTraffic, EnrolmentToken, MachineFacts, ProcessUsage};
use crate::room::presentation::machine::MachineRoom;

#[model]
pub struct MachineView {
    pub id: String,
    pub name: String,
    pub online: bool,
    pub facts: MachineFacts,
    pub enrolled_at: i64,
    pub last_seen_at: Option<i64>,
    /// When the current connection opened.
    pub online_since: Option<i64>,
    pub memory_available_bytes: Option<u64>,
    pub disk_available_bytes: Option<u64>,
    /// Load average per CPU from the last heartbeat.
    pub load: Option<f32>,
    /// Share of all CPUs used, 0 to 1, from the last heartbeat.
    pub cpu: Option<f32>,
    /// The busiest programs from the last heartbeat; empty while offline.
    pub processes: Vec<ProcessUsage>,
    /// Seconds since the machine booted, while connected.
    pub uptime_seconds: Option<i64>,
    /// How many servers this machine is the bridge of.
    pub bridge_for: u32,
    /// What it is as an entrance; `None` for a cloud machine and for one shared with the viewer.
    pub entrance: Option<EntranceView>,
    /// Who holds its memory; `None` while it is offline.
    pub room: Option<MachineRoom>,
    /// What its links to game machines carry, from the last heartbeat, while it serves a bridge.
    pub bridge_traffic: Option<BridgeTraffic>,
    /// The owner's name when the machine is shared with the viewer; `None` on their own.
    pub owner: Option<String>,
    /// The owner offers it to automatic placement.
    pub auto_placement: bool,
}

impl From<MachineState> for MachineView {
    fn from(state: MachineState) -> Self {
        let MachineState { machine, live } = state;
        let booted = machine.facts.boot_time;
        let uptime_seconds = live.as_ref().filter(|_| booted > 0).map(|_| (now() - booted).max(0));
        let online_since = live.as_ref().map(|status| status.since);
        // A heartbeat has not arrived yet in the first seconds of a connection.
        let last = live.and_then(|status| status.last);
        Self {
            id: machine.id,
            name: machine.name,
            online: online_since.is_some(),
            facts: machine.facts,
            enrolled_at: machine.enrolled_at,
            last_seen_at: machine.last_seen_at,
            online_since,
            memory_available_bytes: last.as_ref().map(|beat| beat.memory_available_bytes),
            disk_available_bytes: last.as_ref().map(|beat| beat.disk_available_bytes),
            load: last.as_ref().map(|beat| beat.load),
            cpu: last.as_ref().map(|beat| beat.cpu),
            bridge_traffic: last.as_ref().and_then(|beat| beat.bridge_traffic),
            processes: last.map(|beat| beat.processes).unwrap_or_default(),
            uptime_seconds,
            bridge_for: 0,
            entrance: None,
            room: None,
            owner: None,
            auto_placement: machine.auto_placement,
        }
    }
}

/// An unspent enrolment token; its secret was shown once and is not kept.
#[model]
pub struct TokenView {
    pub id: String,
    pub name: String,
    pub created_at: i64,
    pub expires_at: i64,
    /// The owner's name when the token is for a shared account.
    pub owner: Option<String>,
}

impl From<EnrolmentToken> for TokenView {
    fn from(token: EnrolmentToken) -> Self {
        Self { id: token.id, name: token.name, created_at: token.created_at, expires_at: token.expires_at, owner: None }
    }
}
