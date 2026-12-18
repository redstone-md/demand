//! Watches online servers and stops those that stayed empty for their `idle_after` minutes: through the
//! same stop as the Stop button, so a cloud machine sleeps with its last server, or by releasing the
//! machine when the server's idle policy says so.

use std::collections::HashMap;
use std::sync::Mutex;

use voltrs::log;

use super::OnDemandService;
use crate::lifecycle::domain::{IdleVerdict, current_count, judge};
use crate::machines::application::{MachineService, OnlineServer};
use crate::machines::domain::{ConsoleEvent, ConsoleLine, RunPhase};
use crate::servers::application::ServerService;
use crate::servers::domain::{IdlePolicy, Server};

/// Who the console names for a stop Demand decided on.
const ACTOR: &str = "Demand";
const MINUTE_MS: i64 = 60_000;

/// When each online server became empty, by server id. Kept in memory: after a restart every clock starts
/// again, so a server is stopped late rather than early.
#[derive(Default)]
pub struct IdleService {
    clocks: Mutex<HashMap<String, i64>>,
}

impl IdleService {
    /// Unix milliseconds when the server will stop if nobody joins; `None` while its clock does not run.
    pub fn sleeps_at(&self, server: &Server) -> Option<i64> {
        let since = *self.lock().get(&server.id)?;
        (server.idle_after > 0).then(|| since + i64::from(server.idle_after) * MINUTE_MS)
    }

    /// Looks at every online server once, at `now` in Unix milliseconds.
    pub async fn tick(&self, now: i64, servers: &ServerService, machines: &MachineService, ondemand: &OnDemandService) {
        let online = machines.live().online_servers();
        self.lock().retain(|id, _| online.iter().any(|seen| &seen.server_id == id));
        for seen in online {
            if let Err(error) = self.check(&seen, now, servers, machines, ondemand).await {
                log::error(&format!("idle check of server {}: {}", seen.server_id, error.message()));
            }
        }
    }

    async fn check(
        &self,
        seen: &OnlineServer,
        now: i64,
        servers: &ServerService,
        machines: &MachineService,
        ondemand: &OnDemandService,
    ) -> voltrs::Result<()> {
        // A server moved to another machine meanwhile is judged where it is now.
        let Some(server) = servers
            .find(&seen.server_id)
            .await?
            .filter(|server| server.machine_id.as_deref() == Some(&seen.machine_id))
        else {
            return Ok(());
        };
        let count = current_count(seen.players.as_ref(), now);
        let since = self.lock().get(&server.id).copied();
        match judge(RunPhase::Online, count, since, now, server.idle_after) {
            IdleVerdict::Keep { empty_since: Some(since) } => {
                self.lock().insert(server.id.clone(), since);
            }
            IdleVerdict::Keep { empty_since: None } => {
                self.lock().remove(&server.id);
            }
            IdleVerdict::Stop => {
                // The clock stays on failure, so the next tick tries again.
                match ondemand.policy(&server).await? {
                    IdlePolicy::Release => ondemand.release(&server).await?,
                    IdlePolicy::Sleep => servers.stop(&server, false, machines).await?,
                }
                self.lock().remove(&server.id);
                let line = ConsoleLine::system(now, ConsoleEvent::Idle, server.idle_after.to_string(), Some(ACTOR));
                machines.live().console_note(&seen.machine_id, &server.id, line);
                log::info(&format!("server {} stopped after {} min without players", server.id, server.idle_after));
            }
        }
        Ok(())
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<String, i64>> {
        self.clocks.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}
