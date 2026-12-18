//! What agents report during a session: server phases, console lines and player counts.

use demand_protocol::v1::{ConsoleOutput, PlayerCount, ServerPhase, ServerStatus};
use voltrs::log;

use super::MachineService;
use crate::machines::domain::{RunPhase, ServerRun};

/// Agents send a console line at most; more is cut.
const MAX_DETAIL: usize = 300;

impl MachineService {
    /// Stores a server status the agent of session `serial` sent.
    pub fn server_reported(&self, id: &str, serial: u64, status: ServerStatus) {
        let phase = match status.phase() {
            ServerPhase::Installing => RunPhase::Installing,
            ServerPhase::Starting => RunPhase::Starting,
            ServerPhase::Online => RunPhase::Online,
            ServerPhase::Stopping => RunPhase::Stopping,
            ServerPhase::Failed => RunPhase::Failed,
            ServerPhase::Removed => {
                self.live.server(id, serial, &status.id, None);
                return;
            }
            ServerPhase::Offline | ServerPhase::Unspecified => RunPhase::Offline,
        };
        let detail = status.detail.chars().take(MAX_DETAIL).collect();
        let before = self.live.server(id, serial, &status.id, Some(ServerRun { phase, detail }));
        // A machine that sleeps between sessions goes back to sleep when its last server stops.
        let stopped = matches!(phase, RunPhase::Offline | RunPhase::Failed)
            && before.is_some_and(|run| !matches!(run.phase, RunPhase::Offline | RunPhase::Failed));
        if let Some(waker) = self.waker.get().filter(|_| stopped && !self.live.busy(id)) {
            let (waker, id) = (waker.clone(), id.to_owned());
            tokio::spawn(async move {
                if let Err(error) = waker.sleep(&id).await {
                    log::error(&format!("machine {id} cannot sleep: {}", error.message()));
                }
            });
        }
    }

    /// Keeps console lines the agent of session `serial` sent.
    pub fn console_reported(&self, id: &str, serial: u64, output: ConsoleOutput) {
        self.live.console_output(id, serial, &output.id, output.lines);
    }

    /// Keeps a player count the agent of session `serial` sent.
    pub fn players_reported(&self, id: &str, serial: u64, count: PlayerCount) {
        self.live.players(id, serial, &count.server_id, count.online, count.max, count.names);
    }
}
