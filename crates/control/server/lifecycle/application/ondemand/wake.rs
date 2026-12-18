//! Waking a server that has no machine: place it on an own machine or create the cheapest cloud machine,
//! wait for the agent, restore the latest backup, then start it and follow it until it is online. A
//! failure before the start gives back what was placed, so the next wake begins clean.

use std::time::Duration;

use async_trait::async_trait;
use voltrs::{Error, Result, log};

use super::journal::Journal;
use crate::lifecycle::domain::{Cycle, Stage};
use crate::machines::domain::RunPhase;
use crate::servers::application::WakeClaim;
use crate::servers::domain::Server;

/// Where a wake put the server.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Placed {
    pub machine_id: String,
    /// A cloud machine created for this wake, deleted again if the wake fails before the start.
    pub created: bool,
}

#[async_trait]
pub trait WakeSteps: Send + Sync {
    type Guard: Send;
    fn hold(&self, machine_id: &str) -> Self::Guard;
    /// Picks an own machine or creates a cloud one, within budget, and records it on the server.
    async fn place(&self, server: &Server) -> Result<Placed>;
    /// Waits until the machine's agent is connected, so nothing is sent to a machine still booting.
    async fn wait_ready(&self, machine_id: &str) -> Result<()>;
    async fn has_backup(&self, server: &Server) -> Result<bool>;
    async fn restore(&self, server: &Server, guard: Self::Guard) -> Result<()>;
    /// Records that the machine now holds the server's data, so a later start needs no wake.
    async fn restored(&self, server: &Server) -> Result<()>;
    /// Gives back a placement whose wake failed.
    async fn undo(&self, server: &Server, placed: &Placed) -> Result<()>;
    async fn start(&self, server: &Server) -> Result<()>;
    /// The server's phase as its machine reports it.
    fn phase(&self, server: &Server) -> Option<RunPhase>;
    /// How often, and for how long, the start is followed.
    fn follow(&self) -> (Duration, Duration);
    fn note(&self, server: &Server, stage: Stage, detail: &str);
}

/// Runs one wake of `server` while `claim` keeps others out.
pub async fn wake<S: WakeSteps>(steps: &S, journal: &Journal, claim: WakeClaim, server: &Server) -> Result<()> {
    journal.begin(&server.id, Cycle::Wake);
    let outcome = run(steps, journal, server).await;
    if let Err(error) = &outcome {
        steps.note(server, Stage::Starting, error.message());
    }
    journal.finish(&server.id, outcome.as_ref().err().map(|error| error.message().to_owned()));
    drop(claim);
    outcome
}

async fn run<S: WakeSteps>(steps: &S, journal: &Journal, server: &Server) -> Result<()> {
    let enter = |server: &Server, stage: Stage| {
        journal.enter(&server.id, stage);
        steps.note(server, stage, "");
    };
    journal.enter(&server.id, Stage::CreatingMachine);
    let placed = steps.place(server).await?;
    let server = Server { machine_id: Some(placed.machine_id.clone()), ..server.clone() };
    let prepared = async {
        steps.wait_ready(&placed.machine_id).await?;
        steps.note(&server, Stage::CreatingMachine, "");
        if steps.has_backup(&server).await? {
            enter(&server, Stage::RestoringBackup);
            steps.restore(&server, steps.hold(&placed.machine_id)).await?;
        }
        steps.restored(&server).await
    };
    if let Err(error) = prepared.await {
        if let Err(undo) = steps.undo(&server, &placed).await {
            log::error(&format!("server {}: wake left machine {}: {}", server.id, placed.machine_id, undo.message()));
        }
        return Err(error);
    }
    enter(&server, Stage::Starting);
    steps.start(&server).await?;
    follow(steps, journal, &server).await
}

/// Records installing and starting as the agent reports them, until the server is online.
async fn follow<S: WakeSteps>(steps: &S, journal: &Journal, server: &Server) -> Result<()> {
    let (every, limit) = steps.follow();
    let mut seen = RunPhase::Starting;
    let online = tokio::time::timeout(limit, async {
        loop {
            match steps.phase(server) {
                Some(RunPhase::Online) => return Ok(()),
                Some(RunPhase::Failed) => return Err(Error::bad_request("The server failed to start.")),
                Some(phase @ (RunPhase::Installing | RunPhase::Starting)) if phase != seen => {
                    seen = phase;
                    let stage = if phase == RunPhase::Installing { Stage::Installing } else { Stage::Starting };
                    journal.enter(&server.id, stage);
                }
                _ => {}
            }
            tokio::time::sleep(every).await;
        }
    });
    online.await.map_err(|_| Error::bad_request("The server did not come online in time."))??;
    journal.enter(&server.id, Stage::Online);
    Ok(())
}
