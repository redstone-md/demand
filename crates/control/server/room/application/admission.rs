//! Starting a server where there is room for it: one decision at a time, its room held for every start until its
//! agent reports it, and swaps that run in the background.

use std::sync::Arc;

use async_trait::async_trait;
use voltrs::{Error, Result, log};

use super::slots::{Reservation, Slots};
use crate::room::domain::{Decision, Grounds, Holding, Plan, Target, plan};
use crate::servers::domain::Server;

/// What starts and stops the servers of one start; the live implementation talks to their machines.
#[async_trait]
pub trait Fleet: Send + Sync + 'static {
    /// Where `server` could start, and who runs there and under its limit now.
    async fn grounds(&self, server: &Server) -> Result<Grounds>;
    /// Whether `server` could start at `target` now, room aside, so nothing is stopped for a start that must fail.
    async fn check(&self, server: &Server, target: &Target) -> Result<()>;
    /// Ties `server` to the machine it was given, so that it counts there from now on.
    async fn settle(&self, server: &Server, target: &Target) -> Result<Server>;
    /// Shows `server` as on its way and keeps its machine awake until the start is over.
    async fn begin(&self, server: &Server);
    async fn stop(&self, server_id: &str, makes_room_for: &Server) -> Result<()>;
    /// Waits until the server is offline.
    async fn stopped(&self, server_id: &str) -> Result<()>;
    async fn launch(&self, server: &Server) -> Result<Launch>;
    /// Waits until the agent reports the start, or it is clear that it will not.
    async fn settled(&self, server: &Server);
    /// The start is over, or never happened: what `settle` and `begin` took is given back.
    async fn end(&self, server: &Server);
}

/// How a server was started.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Launch {
    Started,
    /// Its machine is being created first.
    Waking,
}

/// What came of asking for a start.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Started {
    Now(Launch),
    /// These servers, by id, stop first; the start follows in the background.
    AfterStopping(Vec<String>),
}

#[derive(Default)]
pub struct Admission {
    pub slots: Slots,
    /// Decisions go one at a time, so two starts never take the same room.
    turn: tokio::sync::Mutex<()>,
}

impl Admission {
    /// What starting the server `grounds` were read for comes to now.
    pub fn plan(&self, grounds: Grounds) -> Result<Plan> {
        let given = self.slots.now();
        plan(grounds, &given.starting, &given.leaving).ok_or_else(|| Error::internal("a start without a place"))
    }

    pub async fn start<F: Fleet>(&self, fleet: F, server: &Server) -> Result<Started> {
        let turn = self.turn.lock().await;
        // Read before the machines: room is given back only after its server is seen running.
        let given = self.slots.now();
        given.free(&server.id)?;
        let grounds = fleet.grounds(server).await?;
        if matches!(grounds.holding, Holding::Busy | Holding::Online(_)) {
            drop(turn);
            return fleet.launch(server).await.map(Started::Now);
        }
        let plan = plan(grounds, &given.starting, &given.leaving);
        let Plan { target, decision, running } = plan.ok_or_else(|| Error::internal("a start without a place"))?;
        let leaving = match decision {
            Decision::Refuse(refusal) => return Err(refusal.error()),
            Decision::Admit => Vec::new(),
            Decision::Swap(leaving) => {
                fleet.check(server, &target).await?;
                leaving
            }
        };
        let server = fleet.settle(server, &target).await?;
        let place = self.slots.reserve(&server.id, &leaving);
        drop(turn);
        let fleet = Arc::new(fleet);
        if leaving.is_empty() {
            let launch = fleet.launch(&server).await;
            if launch.is_err() {
                fleet.end(&server).await;
            }
            let launch = launch?;
            tokio::spawn(async move {
                fleet.settled(&server).await;
                drop(place);
            });
            return Ok(Started::Now(launch));
        }
        let down: Vec<String> =
            running.into_iter().filter(|member| member.holding == Holding::Stopping).map(|member| member.id).collect();
        let stopping = leaving.clone();
        tokio::spawn(async move {
            fleet.begin(&server).await;
            if let Err(error) = swap(fleet.as_ref(), &place, &server, &leaving, &down).await {
                log::error(&format!("swap for server {}: {}", server.id, error.message()));
                place.failed(&error);
            }
            fleet.end(&server).await;
            drop(place);
        });
        Ok(Started::AfterStopping(stopping))
    }
}

/// Stops `leaving`, except those already going `down`, and starts `server` once all are offline.
async fn swap<F: Fleet>(
    fleet: &F,
    place: &Reservation,
    server: &Server,
    leaving: &[String],
    down: &[String],
) -> Result<()> {
    for id in leaving.iter().filter(|id| !down.contains(id)) {
        fleet.stop(id, server).await?;
        place.yielded(id);
    }
    for id in leaving {
        fleet.stopped(id).await?;
    }
    if place.cleared() {
        fleet.launch(server).await?;
        fleet.settled(server).await;
    }
    Ok(())
}
