//! Starting a server of a library within its limit: one decision at a time, a place held for every start
//! until its agent reports it, and swaps that run in the background.

use std::sync::Arc;

use async_trait::async_trait;
use voltrs::{Result, log};

use super::slots::{Reservation, Slots};
use crate::libraries::domain::{Capacity, Decision, Holding, Library, Member, decide, occupied};
use crate::servers::domain::Server;

/// What starts and stops the servers of one start; the live implementation talks to their machines.
#[async_trait]
pub trait Fleet: Send + Sync + 'static {
    /// Every server of the library with what it does now.
    async fn members(&self, library: &Library) -> Result<Vec<Member>>;
    /// Memory of the library's machine for its servers and what `server` takes of it.
    async fn memory(&self, library: &Library, server: &Server) -> Result<Option<(u32, u32)>>;
    /// Whether `server` could start now, places aside, so nothing is stopped for a start that must fail.
    async fn check(&self, server: &Server) -> Result<()>;
    /// Shows `server` as on its way and keeps its machine awake until the start is over.
    async fn begin(&self, server: &Server);
    async fn stop(&self, server_id: &str, makes_room_for: &Server) -> Result<()>;
    /// Waits until the server is offline.
    async fn stopped(&self, server_id: &str) -> Result<()>;
    async fn launch(&self, server: &Server) -> Result<Launch>;
    /// Waits until the agent reports the start, or it is clear that it will not.
    async fn settled(&self, server: &Server);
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
    /// Decisions go one at a time, so two starts never take the same place.
    turn: tokio::sync::Mutex<()>,
}

impl Admission {
    pub async fn start<F: Fleet>(&self, fleet: F, library: &Library, server: &Server) -> Result<Started> {
        let turn = self.turn.lock().await;
        // Read before the machines: a place is given back only after its server is seen running.
        let given = self.slots.now();
        given.free(&server.id)?;
        let members = fleet.members(library).await?;
        let own = members.iter().find(|member| member.id == server.id).map(|member| member.holding);
        if matches!(own, Some(Holding::Busy | Holding::Online(_))) {
            drop(turn);
            return fleet.launch(server).await.map(Started::Now);
        }
        let capacity = Capacity {
            max_running: usize::try_from(library.max_running).unwrap_or(usize::MAX),
            memory: fleet.memory(library, server).await?,
        };
        let leaving = match decide(capacity, &occupied(&members, &given.starting, &given.leaving, &server.id)) {
            Decision::Refuse(refusal) => return Err(refusal.error(&library.name)),
            Decision::Admit => Vec::new(),
            Decision::Swap(leaving) => {
                fleet.check(server).await?;
                leaving
            }
        };
        let place = self.slots.reserve(&server.id, &leaving);
        drop(turn);
        let (fleet, server) = (Arc::new(fleet), server.clone());
        if leaving.is_empty() {
            let launch = fleet.launch(&server).await?;
            tokio::spawn(async move {
                fleet.settled(&server).await;
                drop(place);
            });
            return Ok(Started::Now(launch));
        }
        let down: Vec<String> =
            members.into_iter().filter(|member| member.holding == Holding::Stopping).map(|member| member.id).collect();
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
