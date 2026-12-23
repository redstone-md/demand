//! Agent sessions as other modules see them: when an agent is ready for commands or gone, when a server's
//! phase changes, and when a bridge asks for a sleeping server to start.

use std::net::IpAddr;
use std::sync::{Arc, PoisonError, RwLockReadGuard};

use demand_protocol::v1::SetAside;

use super::{LiveStatus, MachineService};

/// Told about agent sessions. Calls come from the gateway's session tasks, so implementations must return
/// quickly and do their work in tasks of their own.
pub trait AgentObserver: Send + Sync {
    /// The agent of `machine_id` got its Welcome and takes commands.
    fn session_ready(&self, machine_id: &str);
    /// The agent's session ended; its servers are no longer reachable.
    fn session_ended(&self, _machine_id: &str) {}
    /// A server on `machine_id` moved to another phase.
    fn phase_changed(&self, _machine_id: &str, _server_id: &str) {}
    /// A heartbeat of `machine_id` arrived, about every half minute.
    fn usage_reported(&self, _machine_id: &str, _status: &LiveStatus) {}
    /// The agent of `machine_id` asked for `server_id` to start, as its bridge.
    fn wake_requested(&self, _machine_id: &str, _server_id: &str) {}
    /// Machine `machine_id` keeps data of a server that lives elsewhere now.
    fn set_aside(&self, _machine_id: &str, _aside: &SetAside) {}
}

impl MachineService {
    /// Lets another module follow agent sessions.
    pub fn add_agent_observer(&self, observer: Arc<dyn AgentObserver>) {
        self.agent_observers.write().unwrap_or_else(PoisonError::into_inner).push(observer);
    }

    pub(super) fn agent_observers(&self) -> RwLockReadGuard<'_, Vec<Arc<dyn AgentObserver>>> {
        self.agent_observers.read().unwrap_or_else(PoisonError::into_inner)
    }

    /// The gateway sent Welcome and the queued commands to machine `id`.
    pub fn ready(&self, id: &str) {
        for observer in self.agent_observers().iter() {
            observer.session_ready(id);
        }
    }

    /// Machine `id` asked, as a bridge, for server `server_id` to start.
    pub fn wake_requested(&self, id: &str, server_id: &str) {
        for observer in self.agent_observers().iter() {
            observer.wake_requested(id, server_id);
        }
    }

    pub(super) fn phase_changed(&self, id: &str, server_id: &str) {
        for observer in self.agent_observers().iter() {
            observer.phase_changed(id, server_id);
        }
    }

    /// The address machine `id` connects from, while it is connected.
    pub fn address(&self, id: &str) -> Option<IpAddr> {
        self.live.status(id).and_then(|status| status.address)
    }
}
