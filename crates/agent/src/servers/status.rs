//! The phase each server is in, kept here and reported to the gateway.

use demand_protocol::v1::{ServerPhase, ServerStatus, agent_message};

use super::{Supervisor, lock};

impl Supervisor {
    /// Whether a stop or a removal came while `run` was installing or preparing; reports it stopped if so.
    pub(super) fn halted(&self, id: &str) -> bool {
        let removed = lock(&self.inner.removed).contains(id);
        let halted = lock(&self.inner.halted).remove(id);
        if halted && !removed {
            self.report(id, ServerPhase::Offline, "");
        }
        halted || removed
    }

    pub(super) fn phase(&self, id: &str) -> Option<ServerPhase> {
        lock(&self.inner.statuses).get(id).map(ServerStatus::phase)
    }

    pub(super) fn report(&self, id: &str, phase: ServerPhase, detail: &str) {
        if lock(&self.inner.removed).contains(id) {
            return;
        }
        let update = ServerStatus { id: id.to_owned(), phase: phase.into(), detail: detail.to_owned() };
        lock(&self.inner.statuses).insert(id.to_owned(), update.clone());
        let _ = self.inner.updates.send(agent_message::Body::ServerStatus(update));
    }
}

pub(super) fn status(id: &str, phase: ServerPhase, detail: &str) -> agent_message::Body {
    agent_message::Body::ServerStatus(ServerStatus {
        id: id.to_owned(),
        phase: phase.into(),
        detail: detail.to_owned(),
    })
}
