//! Player counts the agents report, kept with the connection that reported them.

use super::Live;
use crate::app::now_ms;
use crate::machines::domain::{Players, RunPhase};

/// An agent lists at most this many names; more would be a misbehaving client filling memory.
const MAX_NAMES: usize = 100;
const MAX_NAME: usize = 32;

/// A server that is online on a connected machine, with its last player count.
pub struct OnlineServer {
    pub machine_id: String,
    pub server_id: String,
    pub players: Option<Players>,
}

impl Live {
    /// Stores a count sent on connection `serial` for a server it reported online; others are dropped, so
    /// a late count cannot outlive the session it belongs to.
    pub fn players(&self, id: &str, serial: u64, server_id: &str, online: u32, max: Option<u32>, names: Vec<String>) {
        let mut entries = self.lock();
        let Some(entry) = entries.get_mut(id).filter(|entry| entry.serial == serial) else { return };
        if entry.servers.get(server_id).is_none_or(|run| run.phase != RunPhase::Online) {
            return;
        }
        let at = now_ms();
        entry.contact_at = Some(at);
        let names = names.into_iter().take(MAX_NAMES).map(|name| name.chars().take(MAX_NAME).collect()).collect();
        entry.players.insert(server_id.to_owned(), Players { online, max, names, at });
    }

    /// The last count of a server on machine `id`; `None` when it was never counted on this connection.
    pub fn players_of(&self, id: &str, server_id: &str) -> Option<Players> {
        self.lock().get(id)?.players.get(server_id).cloned()
    }

    /// Every server online on a connected machine.
    pub fn online_servers(&self) -> Vec<OnlineServer> {
        self.lock()
            .iter()
            .flat_map(|(machine_id, entry)| {
                entry.servers.iter().filter(|(_, run)| run.phase == RunPhase::Online).map(|(server_id, _)| {
                    OnlineServer {
                        machine_id: machine_id.clone(),
                        server_id: server_id.clone(),
                        players: entry.players.get(server_id).cloned(),
                    }
                })
            })
            .collect()
    }
}
