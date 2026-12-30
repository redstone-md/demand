//! Agent sessions and backup jobs, as bridges follow them. Each event runs in its own task: neither the
//! gateway nor a backup must wait for the database.

use std::future::Future;
use std::sync::Arc;

use voltrs::{Result, log};

use super::BridgeService;
use crate::app::{now, now_ms};
use crate::machines::application::{AgentObserver, Hold};
use crate::machines::domain::RunPhase;
use crate::storage::application::JobObserver;

/// An agent repeats every server's phase right after it connects; seconds.
const REPEATS: i64 = 5;

impl BridgeService {
    pub(super) fn spawn<F, Fut>(&self, what: String, work: F)
    where
        F: FnOnce(Arc<BridgeService>) -> Fut + Send + 'static,
        Fut: Future<Output = Result<()>> + Send,
    {
        let Some(me) = self.me.upgrade() else { return };
        tokio::spawn(async move {
            if let Err(error) = work(me).await {
                log::error(&format!("bridges, {what}: {}", error.message()));
            }
        });
    }

    /// Follows the server into its new phase; returns how long its start took when it just came online.
    fn track(&self, machine_id: &str, server_id: &str) -> Option<u32> {
        let machines = self.machines().ok()?;
        let phase = machines.live().server_run(machine_id, server_id)??.phase;
        if matches!(phase, RunPhase::Offline | RunPhase::Failed) {
            self.lock_joined().remove(server_id);
        }
        if matches!(phase, RunPhase::Installing | RunPhase::Starting) {
            self.lock_called_back().remove(server_id);
        }
        let whole = machines.live().status(machine_id).is_some_and(|status| now() - status.since > REPEATS);
        self.clock.observe(server_id, phase, now_ms(), whole)
    }

    /// Keeps the machine of a server a player waits for awake, taken before whatever just ended lets it sleep.
    fn hold_for_knock(&self, machine_id: &str, server_id: &str) -> Option<Hold> {
        self.knocks.waits(server_id, now_ms()).then(|| self.machines().ok()).flatten().map(|m| m.hold(machine_id))
    }
}

impl AgentObserver for BridgeService {
    fn session_ready(&self, machine_id: &str) {
        let id = machine_id.to_owned();
        self.spawn(format!("machine {id} connected"), |me| async move { me.machine_connected(&id).await });
    }

    fn session_ended(&self, machine_id: &str) {
        let id = machine_id.to_owned();
        self.spawn(format!("machine {id} disconnected"), |me| async move { me.machine_disconnected(&id).await });
    }

    fn phase_changed(&self, machine_id: &str, server_id: &str) {
        let took = self.track(machine_id, server_id);
        let hold = self.hold_for_knock(machine_id, server_id);
        let id = server_id.to_owned();
        let phase =
            self.machines().ok().and_then(|it| it.live().server_run(machine_id, server_id)?.map(|run| run.phase));
        let settled =
            matches!(phase, Some(RunPhase::Online | RunPhase::Stopping | RunPhase::Offline | RunPhase::Failed));
        self.spawn(format!("server {id}"), move |me| async move {
            if let Some(seconds) = took {
                me.bridges.start_took(&id, seconds).await?;
            }
            me.server_moved_on(&id).await?;
            drop(hold);
            // The whitelist is there to read from the start on, and until a stopped server is put away.
            if settled { me.whitelist_changed(&id).await } else { Ok(()) }
        });
    }

    fn wake_requested(&self, machine_id: &str, server_id: &str) {
        let (machine, server) = (machine_id.to_owned(), server_id.to_owned());
        self.spawn(format!("wake of server {server}"), |me| async move { me.wake(&machine, &server).await });
    }
}

impl JobObserver for BridgeService {
    fn job_changed(&self, machine_id: &str, server_id: &str) {
        let hold = self.hold_for_knock(machine_id, server_id);
        let id = server_id.to_owned();
        self.spawn(format!("backup of server {id}"), move |me| async move {
            me.server_moved_on(&id).await?;
            drop(hold);
            Ok(())
        });
    }
}
