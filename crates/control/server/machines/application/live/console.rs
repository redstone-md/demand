//! The consoles of the servers on connected machines.

use super::Live;
use crate::app::now_ms;
use crate::machines::application::console::{ConsoleLog, ConsoleSlice};
use crate::machines::domain::ConsoleLine;

impl Live {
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
}
