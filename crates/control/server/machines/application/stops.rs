//! What happens when a server on a machine stops: observers such as backups may keep the machine awake with a
//! `Hold`, and a machine that sleeps between sessions goes back to sleep once nothing runs or holds it.

use std::sync::{Arc, PoisonError, Weak};

use demand_protocol::v1::{ServerPhase, ServerStatus};
use voltrs::{Error, Result, log};

use super::MachineService;
use crate::machines::domain::{RunPhase, ServerRun};

/// Agents send a console line at most; more is cut.
const MAX_DETAIL: usize = 300;
const HELD: &str = "A backup is running on this machine; try again when it ends.";

/// Keeps a machine from sleeping or being deleted while it lives.
pub struct Hold {
    fleet: Weak<MachineService>,
    machine_id: String,
}

impl Drop for Hold {
    fn drop(&mut self) {
        if let Some(fleet) = self.fleet.upgrade() {
            fleet.unhold(&self.machine_id);
        }
    }
}

/// Told when a server stops, while `hold` keeps its machine awake; dropping the hold lets it sleep.
pub trait StopObserver: Send + Sync {
    /// The server's files are being changed: it runs, or someone edits them.
    fn touched(&self, _server_id: &str) {}
    /// Refuses a change of the server's files that would be lost now.
    fn may_change(&self, _server_id: &str) -> Result<()> {
        Ok(())
    }
    fn stopped(&self, machine_id: &str, server_id: &str, before: RunPhase, after: RunPhase, hold: Hold);
}

impl MachineService {
    /// Lets other modules act on stopped servers before their machine sleeps, each with a hold of its own.
    pub fn add_stop_observer(&self, observer: Arc<dyn StopObserver>) {
        self.stop_observers.write().unwrap_or_else(PoisonError::into_inner).push(observer);
    }

    /// Keeps machine `id` awake until the hold is dropped.
    pub fn hold(&self, id: &str) -> Hold {
        *self.lock_holds().entry(id.to_owned()).or_default() += 1;
        Hold { fleet: self.me.clone(), machine_id: id.to_owned() }
    }

    /// Refuses to delete a machine something holds.
    pub(super) fn not_held(&self, id: &str) -> Result<()> {
        if self.lock_holds().contains_key(id) { Err(Error::conflict(HELD)) } else { Ok(()) }
    }

    pub(super) fn touched(&self, server_id: &str) {
        for observer in self.stop_observers.read().unwrap_or_else(PoisonError::into_inner).iter() {
            observer.touched(server_id);
        }
    }

    /// Refuses a change that a move or a release of the server would lose.
    pub fn may_change(&self, server_id: &str) -> Result<()> {
        let observers = self.stop_observers.read().unwrap_or_else(PoisonError::into_inner);
        observers.iter().try_for_each(|observer| observer.may_change(server_id))
    }

    fn unhold(&self, id: &str) {
        let mut holds = self.lock_holds();
        if let Some(count) = holds.get_mut(id) {
            *count -= 1;
            if *count == 0 {
                holds.remove(id);
                drop(holds);
                self.sleep_if_idle(id);
            }
        }
    }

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
        let before = before.map(|run| run.phase);
        let down = |phase: RunPhase| matches!(phase, RunPhase::Offline | RunPhase::Failed);
        // Dropped at the end when nobody took one of their own, which puts an idle machine to sleep.
        let hold = before.filter(|before| down(phase) && !down(*before)).map(|before| {
            for observer in self.stop_observers.read().unwrap_or_else(PoisonError::into_inner).iter() {
                observer.stopped(id, &status.id, before, phase, self.hold(id));
            }
            self.hold(id)
        });
        // After the stop observers, so whoever follows phases already sees that a backup is coming.
        if before != Some(phase) {
            self.phase_changed(id, &status.id);
            if matches!(phase, RunPhase::Installing | RunPhase::Starting | RunPhase::Online) {
                self.touched(&status.id);
            }
        }
        drop(hold);
    }

    /// Puts a machine that sleeps between sessions to sleep, unless a server runs or something holds it.
    pub(super) fn sleep_if_idle(&self, id: &str) {
        if self.live.busy(id) || self.lock_holds().contains_key(id) {
            return;
        }
        if let Some(waker) = self.waker.get() {
            let (waker, id) = (waker.clone(), id.to_owned());
            tokio::spawn(async move {
                if let Err(error) = waker.sleep(&id).await {
                    log::error(&format!("machine {id} cannot sleep: {}", error.message()));
                }
            });
        }
    }

    fn lock_holds(&self) -> std::sync::MutexGuard<'_, std::collections::HashMap<String, usize>> {
        self.holds.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}
