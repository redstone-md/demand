//! Waking a server that cannot start where it is: place it on an own machine or create the cheapest cloud
//! machine, wait for the agent, restore the latest backup, then start it and follow it until it is online. A
//! failure before the start gives back what was placed, so the next wake begins clean, and a server that was
//! moving is back on the machine it was leaving, whose files stay until the restore is done.

use std::time::Duration;

use async_trait::async_trait;
use voltrs::{Error, Result, log};

use super::journal::Journal;
use crate::lifecycle::domain::{Cycle, Stage};
use crate::machines::domain::RunPhase;
use crate::servers::application::WakeClaim;
use crate::servers::domain::Server;

/// How a start is followed: how often, for how long, and how long the agent may stay silent.
#[derive(Clone, Copy, Debug)]
pub struct Follow {
    pub every: Duration,
    pub limit: Duration,
    /// With no phase reported after the start for this long, the start went nowhere.
    pub silence: Duration,
}

/// Where a wake put the server.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Placed {
    pub machine_id: String,
    /// A cloud machine made for this server alone, deleted again if the wake fails before the server starts.
    pub created: bool,
    /// The machine was already the server's, as after a wake cut short; a failed wake leaves it assigned.
    pub reused: bool,
    /// The data has to come from the backup; false when the server found room where its files are.
    pub restore: bool,
    /// The own machine the server moves away from.
    pub from: Option<String>,
}

impl Placed {
    /// The machine the server already had.
    pub fn kept(machine_id: &str, restore: bool) -> Self {
        Self { machine_id: machine_id.to_owned(), created: false, reused: true, restore, from: None }
    }
}

#[async_trait]
pub trait WakeSteps: Send + Sync {
    type Guard: Send;
    fn hold(&self, machine_id: &str) -> Self::Guard;
    /// Picks an own machine or creates a cloud one, within budget, and records it on the server.
    /// `enter` records a stage that placing goes through, such as the backup before a move.
    async fn place(&self, server: &Server, enter: &(dyn Fn(Stage) + Send + Sync)) -> Result<Placed>;
    /// Waits until the machine's agent is connected, so nothing is sent to a machine still booting.
    async fn wait_ready(&self, machine_id: &str) -> Result<()>;
    async fn has_backup(&self, server: &Server) -> Result<bool>;
    async fn restore(&self, server: &Server, guard: Self::Guard) -> Result<()>;
    /// Records that the machine now holds the server's data, so a later start needs no wake.
    async fn restored(&self, server: &Server) -> Result<()>;
    /// Removes the files left on the machine a server moved away from, now that they are restored elsewhere.
    async fn leave(&self, server: &Server, machine_id: &str);
    /// Gives back a placement whose wake failed before the server started.
    async fn undo(&self, server: &Server, placed: &Placed) -> Result<()>;
    /// Lets a kept machine sleep again once nothing runs on it.
    fn rest(&self, machine_id: &str);
    async fn start(&self, server: &Server) -> Result<()>;
    /// The server's phase as its machine reports it.
    fn phase(&self, server: &Server) -> Option<RunPhase>;
    fn follow(&self) -> Follow;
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
    let mut placed = steps.place(server, &|stage| enter(server, stage)).await?;
    let server = Server { machine_id: Some(placed.machine_id.clone()), ..server.clone() };
    // Keeps the machine awake between the restore's end and the agent's first report of the start.
    let mut hold = Some(steps.hold(&placed.machine_id));
    let prepared = async {
        steps.wait_ready(&placed.machine_id).await?;
        steps.note(&server, Stage::CreatingMachine, "");
        if !placed.restore {
            return Ok(());
        }
        if steps.has_backup(&server).await? {
            enter(&server, Stage::RestoringBackup);
            steps.restore(&server, steps.hold(&placed.machine_id)).await?;
        } else if placed.from.is_some() {
            // Its files are on the machine it leaves; starting without them would begin an empty world.
            return Err(Error::bad_request("The backup to move the server with was not found."));
        }
        steps.restored(&server).await
    };
    if let Err(error) = prepared.await {
        drop(hold.take());
        give_back(steps, &server, &placed).await;
        return Err(error);
    }
    if let Some(from) = placed.from.take() {
        steps.leave(&server, &from).await;
    }
    enter(&server, Stage::Starting);
    let started = match steps.start(&server).await {
        Ok(()) => follow(steps, journal, &server, &mut hold).await,
        Err(error) => Err(error),
    };
    // Never heard of after the start: nothing runs there, so the machine must not stay up and billed.
    if started.is_err() && hold.take().is_some() {
        if placed.created {
            give_back(steps, &server, &placed).await;
        } else {
            steps.rest(&placed.machine_id);
        }
    }
    started
}

async fn give_back<S: WakeSteps>(steps: &S, server: &Server, placed: &Placed) {
    if let Err(undo) = steps.undo(server, placed).await {
        log::error(&format!("server {}: wake left machine {}: {}", server.id, placed.machine_id, undo.message()));
    }
}

/// Records installing and starting as the agent reports them, until the server is online. The wake's hold
/// goes with the first report: from then on the server itself keeps the machine awake.
async fn follow<S: WakeSteps>(
    steps: &S,
    journal: &Journal,
    server: &Server,
    hold: &mut Option<S::Guard>,
) -> Result<()> {
    let Follow { every, limit, silence } = steps.follow();
    let started = tokio::time::Instant::now();
    // The journal already shows Starting from the start request; a stage is entered only when it changes.
    let mut stage = Stage::Starting;
    let mut heard = false;
    let online = tokio::time::timeout(limit, async {
        loop {
            match steps.phase(server) {
                Some(RunPhase::Online) => {
                    drop(hold.take());
                    return Ok(());
                }
                Some(RunPhase::Failed) => {
                    drop(hold.take());
                    return Err(Error::bad_request("The server failed to start."));
                }
                Some(phase @ (RunPhase::Installing | RunPhase::Starting)) => {
                    heard = true;
                    drop(hold.take());
                    let now = if phase == RunPhase::Installing { Stage::Installing } else { Stage::Starting };
                    if now != stage {
                        stage = now;
                        journal.enter(&server.id, stage);
                    }
                }
                _ if !heard && started.elapsed() >= silence => {
                    return Err(Error::bad_request(
                        "The machine did not report the server starting; check that its agent is up to date.",
                    ));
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
