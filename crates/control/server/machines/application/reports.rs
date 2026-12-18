//! What agents report during a session: console lines and player counts. Server phases are in `stops`.

use demand_protocol::v1::{ConsoleOutput, PlayerCount};

use super::MachineService;

impl MachineService {
    /// Keeps console lines the agent of session `serial` sent.
    pub fn console_reported(&self, id: &str, serial: u64, output: ConsoleOutput) {
        self.live.console_output(id, serial, &output.id, output.lines);
    }

    /// Keeps a player count the agent of session `serial` sent.
    pub fn players_reported(&self, id: &str, serial: u64, count: PlayerCount) {
        self.live.players(id, serial, &count.server_id, count.online, count.max, count.names);
    }
}
