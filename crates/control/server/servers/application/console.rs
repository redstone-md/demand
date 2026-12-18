//! A server's console: the lines it printed lately, and commands typed into it.

use demand_protocol::v1::{ConsoleInput, ControlMessage, control_message};
use voltrs::{Error, Result};

use super::{NO_MACHINE, ServerService};
use crate::app::now_ms;
use crate::machines::application::{ConsoleSlice, MachineService, OFFLINE};
use crate::machines::domain::{ConsoleEvent, ConsoleLine, RunPhase};
use crate::servers::domain::Server;

/// Longer commands are refused; the agent refuses them too.
const MAX_COMMAND: usize = 1000;
const STOPPED: &str = "The server is not online: commands work once it has started.";

impl ServerService {
    /// The console after `after`, a session and line number from the previous slice; `None` while the
    /// server's machine is offline or it has none.
    pub fn console(
        &self,
        server: &Server,
        machines: &MachineService,
        after: Option<(u64, u64)>,
    ) -> Option<ConsoleSlice> {
        machines.live().console(server.machine_id.as_deref()?, &server.id, after)
    }

    /// Writes a power action of `actor` into the server's console, so everyone watching sees who did it.
    pub fn note(&self, server: &Server, machines: &MachineService, event: ConsoleEvent, actor: &str) {
        self.note_detail(server, machines, event, "", actor);
    }

    /// As `note`, with a detail such as the file that changed.
    pub fn note_detail(
        &self,
        server: &Server,
        machines: &MachineService,
        event: ConsoleEvent,
        detail: &str,
        actor: &str,
    ) {
        if let Some(machine_id) = server.machine_id.as_deref() {
            let line = ConsoleLine::system(now_ms(), event, detail.to_owned(), Some(actor));
            machines.live().console_note(machine_id, &server.id, line);
        }
    }

    /// Types `command` into the running server's console and echoes it there as `actor`'s.
    pub async fn command(&self, server: &Server, command: &str, actor: &str, machines: &MachineService) -> Result<()> {
        let command = command.trim();
        if command.is_empty() {
            return Err(Error::validation([("command", "Type a command")]));
        }
        if command.chars().count() > MAX_COMMAND || command.contains(['\n', '\r']) {
            return Err(Error::validation([("command", "Commands are one line of up to 1000 characters")]));
        }
        let machine_id = server.machine_id.as_deref().ok_or_else(|| Error::bad_request(NO_MACHINE))?;
        let running = match machines.live().server_run(machine_id, &server.id) {
            Some(run) => run.is_some_and(|run| run.phase == RunPhase::Online),
            None => return Err(Error::bad_request(OFFLINE)),
        };
        if !running || machines.live().outbound(machine_id).is_none() {
            return Err(Error::bad_request(STOPPED));
        }
        let input = ConsoleInput { id: server.id.clone(), line: command.to_owned() };
        machines.send(machine_id, ControlMessage { body: Some(control_message::Body::ConsoleInput(input)) }).await?;
        let line = ConsoleLine::command(now_ms(), command.to_owned(), actor);
        machines.live().console_note(machine_id, &server.id, line);
        Ok(())
    }
}
