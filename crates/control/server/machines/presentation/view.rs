//! What machine pages receive: no certificate fingerprints, live figures only while connected.

use voltrs::prelude::*;

use crate::machines::application::MachineState;
use crate::machines::domain::{EnrolmentToken, MachineFacts};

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
}

impl From<MachineState> for MachineView {
    fn from(state: MachineState) -> Self {
        let MachineState { machine, live } = state;
        // A heartbeat has not arrived yet in the first seconds of a connection.
        let reported = live.filter(|status| status.memory_available_bytes > 0);
        Self {
            id: machine.id,
            name: machine.name,
            online: live.is_some(),
            facts: machine.facts,
            enrolled_at: machine.enrolled_at,
            last_seen_at: machine.last_seen_at,
            online_since: live.map(|status| status.since),
            memory_available_bytes: reported.map(|status| status.memory_available_bytes),
            disk_available_bytes: reported.map(|status| status.disk_available_bytes),
            load: reported.map(|status| status.load),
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
}

impl From<EnrolmentToken> for TokenView {
    fn from(token: EnrolmentToken) -> Self {
        Self { id: token.id, name: token.name, created_at: token.created_at, expires_at: token.expires_at }
    }
}
