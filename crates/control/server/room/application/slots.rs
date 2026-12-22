//! Places given out but not visible on a machine yet: servers admitted and not reported by their agent, the
//! servers making room for them, and how each swap goes. In memory only: after a restart no swap is in
//! flight, and the machines say what runs.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, PoisonError};

use voltrs::{Error, Result};

use crate::room::domain::{Swap, SwapStage};

#[derive(Clone, Default)]
pub struct Slots {
    state: Arc<Mutex<State>>,
}

/// What was given out at one moment.
#[derive(Clone, Default)]
pub struct State {
    /// Servers admitted whose agent has not reported the start.
    pub starting: HashSet<String>,
    /// Servers making room, each with the server it makes room for.
    pub leaving: HashMap<String, String>,
    swaps: HashMap<String, Swap>,
    /// Servers put to sleep, each with the server it made room for, until their next start.
    yielded: HashMap<String, String>,
}

impl State {
    /// Refuses a start of a server that is being started or swapped out.
    pub fn free(&self, server_id: &str) -> Result<()> {
        if self.starting.contains(server_id) {
            return Err(Error::conflict("This server is already being started."));
        }
        if self.leaving.contains_key(server_id) {
            return Err(Error::conflict("This server is stopping to make room for another one."));
        }
        Ok(())
    }
}

impl Slots {
    pub fn now(&self) -> State {
        self.lock().clone()
    }

    /// Holds a place for `server_id` while `leaving` make room, until the reservation is dropped.
    pub fn reserve(&self, server_id: &str, leaving: &[String]) -> Reservation {
        let mut state = self.lock();
        state.starting.insert(server_id.to_owned());
        state.leaving.extend(leaving.iter().map(|id| (id.clone(), server_id.to_owned())));
        state.swaps.remove(server_id);
        state.yielded.remove(server_id);
        if !leaving.is_empty() {
            let swap = Swap { stopping: leaving.to_vec(), stage: SwapStage::Stopping, error: None };
            state.swaps.insert(server_id.to_owned(), swap);
        }
        Reservation { slots: self.clone(), server_id: server_id.to_owned() }
    }

    /// The swap that brings `server_id` up, or the last one if it failed.
    pub fn swap(&self, server_id: &str) -> Option<Swap> {
        self.lock().swaps.get(server_id).cloned()
    }

    /// The server that `server_id` last went to sleep for, until it starts again.
    pub fn slept_for(&self, server_id: &str) -> Option<String> {
        self.lock().yielded.get(server_id).cloned()
    }

    /// Calls off the start a swap prepares; false once its server was asked to start, or without a swap. The
    /// servers already stopping still go down.
    pub fn cancel(&self, server_id: &str) -> bool {
        let mut state = self.lock();
        let waiting = state.swaps.get(server_id).is_some_and(|swap| swap.stage == SwapStage::Stopping);
        if waiting {
            state.swaps.remove(server_id);
        }
        waiting
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// A place held for a server; dropping it leaves the count to what the machines report.
pub struct Reservation {
    slots: Slots,
    server_id: String,
}

impl Reservation {
    /// `asleep` stopped for this server.
    pub fn yielded(&self, asleep: &str) {
        self.slots.lock().yielded.insert(asleep.to_owned(), self.server_id.clone());
    }

    /// The servers that made room are offline. False when the start was called off meanwhile.
    pub fn cleared(&self) -> bool {
        let mut state = self.slots.lock();
        state.leaving.retain(|_, starting| starting != &self.server_id);
        let Some(swap) = state.swaps.get_mut(&self.server_id) else { return false };
        swap.stage = SwapStage::Starting;
        true
    }

    /// Keeps why the swap failed for the pages, until the next start of the server.
    pub fn failed(&self, error: &Error) {
        if let Some(swap) = self.slots.lock().swaps.get_mut(&self.server_id) {
            swap.stage = SwapStage::Failed;
            swap.error = Some(error.message().to_owned());
        }
    }
}

impl Drop for Reservation {
    fn drop(&mut self) {
        let mut state = self.slots.lock();
        state.starting.remove(&self.server_id);
        state.leaving.retain(|_, starting| starting != &self.server_id);
        if state.swaps.get(&self.server_id).is_some_and(|swap| swap.stage != SwapStage::Failed) {
            state.swaps.remove(&self.server_id);
        }
    }
}
