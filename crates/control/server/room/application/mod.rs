//! Use cases of room: start a server where it fits, tell what a start would do, and keep the owner's limits.

mod admission;
mod limits;
mod live;
mod sites;
mod slots;
mod starter;
#[cfg(test)]
mod tests;

use std::sync::{Arc, OnceLock};

use voltrs::{AppHandle, Error, Result};

pub use admission::{Launch, Started};
pub use limits::{LimitDraft, MANAGE, MAX_RUNNING, SERVER_FIELD};
pub use starter::Starter;

use admission::{Admission, Fleet};
use live::LiveFleet;

use crate::room::domain::{Decision, LimitRepository, Member, Plan, Swap, Target, occupied};
use crate::servers::domain::Server;

pub struct RoomService {
    limits: Arc<dyn LimitRepository>,
    admission: Admission,
    /// Set at start: the other modules' services are read through it.
    app: OnceLock<AppHandle>,
}

impl RoomService {
    pub fn new(limits: Arc<dyn LimitRepository>) -> Self {
        Self { limits, admission: Admission::default(), app: OnceLock::new() }
    }

    pub fn attach(&self, app: AppHandle) {
        let _ = self.app.set(app);
    }

    /// Starts `server` for `by`: at once, or after empty servers made room. Every start goes through here, so no
    /// machine is given more than it has, whoever asks.
    pub async fn start(&self, server: &Server, by: Starter) -> Result<Started> {
        self.admission.start(LiveFleet::new(self.app()?.clone(), by), server).await
    }

    /// What starting `server` would come to now.
    pub async fn plan(&self, server: &Server, by: Starter) -> Result<Plan> {
        let fleet = LiveFleet::new(self.app()?.clone(), by);
        self.admission.plan(fleet.grounds(server).await?)
    }

    /// Whether `server` could start now without another one stopping for it.
    pub async fn has_room(&self, server: &Server, by: Starter) -> Result<bool> {
        Ok(self.plan(server, by).await?.decision == Decision::Admit)
    }

    /// Whether `server` could start only on a cloud machine that `by` would have to create.
    pub async fn needs_cloud(&self, server: &Server, by: Starter) -> Result<bool> {
        Ok(self.plan(server, by).await?.target == Target::Cloud)
    }

    /// Calls off a start that waits for other servers to stop; false when none does.
    pub fn cancel(&self, server_id: &str) -> bool {
        self.admission.slots.cancel(server_id)
    }

    /// Whether a start of the server was let through and its agent has not reported it yet.
    pub fn starting(&self, server_id: &str) -> bool {
        self.admission.slots.now().starting.contains(server_id)
    }

    /// The swap in progress for the server, or its last one if it failed.
    pub fn swap(&self, server_id: &str) -> Option<Swap> {
        self.admission.slots.swap(server_id)
    }

    /// The server that `server_id` last went to sleep for, until it starts again.
    pub fn slept_for(&self, server_id: &str) -> Option<String> {
        self.admission.slots.slept_for(server_id)
    }

    /// The servers that hold memory of the machine now, seen by `by`.
    pub async fn running_on(&self, machine_id: &str, by: Starter) -> Result<Vec<Member>> {
        let fleet = LiveFleet::new(self.app()?.clone(), by);
        self.running(fleet.on_machine(machine_id).await?)
    }

    /// The servers of the limit that run now, seen by `by`.
    pub async fn running_under(&self, limit_id: &str, by: Starter) -> Result<Vec<Member>> {
        let fleet = LiveFleet::new(self.app()?.clone(), by);
        self.running(fleet.under_limit(&self.server_ids(limit_id).await?).await?)
    }

    fn running(&self, members: Vec<Member>) -> Result<Vec<Member>> {
        let given = self.admission.slots.now();
        Ok(occupied(&members, &given.starting, &given.leaving, ""))
    }

    fn app(&self) -> Result<&AppHandle> {
        self.app.get().ok_or_else(|| Error::internal("room on machines is not known yet"))
    }
}
