//! What a bridge does with a player, from where its server is.

use demand_protocol::v1::BridgeState;

use crate::machines::domain::{RunPhase, ServerRun};

/// Forward while online; turn players away while starting; wake on a knock otherwise. A server whose
/// machine is offline and cannot be woken has no run, and sleeps: a knock then tells control, which
/// refuses the start.
pub fn bridge_state(run: Option<&ServerRun>) -> BridgeState {
    match run.map(|run| run.phase) {
        Some(RunPhase::Online) => BridgeState::Running,
        Some(RunPhase::Waking | RunPhase::Installing | RunPhase::Starting) => BridgeState::Starting,
        Some(RunPhase::Offline | RunPhase::Stopping | RunPhase::Failed) | None => BridgeState::Sleeping,
    }
}
