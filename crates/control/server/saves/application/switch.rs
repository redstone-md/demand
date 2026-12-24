//! A switch from start to end: the server stops as with its Stop button, its backup ends, the saves change
//! places, and it starts again. Whatever fails, one whole save is in play.

use std::time::Duration;

use tokio::time::{sleep, timeout};
use voltrs::{AppHandle, Error, Result, log};

use super::SaveService;
use super::jobs::SaveStage;
use crate::access::domain::Actor;
use crate::bridges::Bridges;
use crate::jobs::Jobs;
use crate::lifecycle::Lifecycle;
use crate::machines::Machines;
use crate::machines::domain::{ConsoleEvent, RunPhase};
use crate::room::Room;
use crate::room::application::Starter;
use crate::room::domain::Decision;
use crate::servers::Servers;
use crate::servers::application::WakeClaim;
use crate::servers::domain::Server;
use crate::storage::Storage;

const PREPARED: &str = "The server is being prepared; try again when it runs.";
const POLL: Duration = Duration::from_millis(500);
/// A stop sends the egg's command, then kills after its grace period.
const STOP_LIMIT: Duration = Duration::from_secs(5 * 60);
const BACKUP_LIMIT: Duration = Duration::from_secs(2 * 60 * 60);
/// How long the machine stays held after the start was sent, for its agent to report the server starting.
const SETTLE: Duration = Duration::from_secs(30);

/// Who switches, and whether a running server may be stopped for it.
#[derive(Clone)]
pub struct Switcher {
    pub actor: Actor,
    pub restart: bool,
}

/// What the server does, seen from a change of its files.
pub enum Rest {
    Stopped,
    Running,
}

/// Whether the server's files may change now; `Running` when it would have to stop for that. A start checks for a
/// change after taking its place, and a change looks for that place after its claim, so one of them always gives way.
pub async fn rest(app: &AppHandle, server: &Server) -> Result<Rest> {
    app.state::<Lifecycle>().ondemand.not_releasing(&server.id)?;
    if app.state::<Room>().service.starting(&server.id) {
        return Err(Error::conflict(PREPARED));
    }
    let run = app.state::<Servers>().service.run(server, &app.state::<Machines>().service).await?;
    match run.map(|run| run.phase) {
        Some(RunPhase::Offline | RunPhase::Failed) => Ok(Rest::Stopped),
        Some(RunPhase::Online | RunPhase::Starting | RunPhase::Stopping) => Ok(Rest::Running),
        Some(RunPhase::Installing | RunPhase::Waking) => Err(Error::conflict(PREPARED)),
        None => Err(Error::bad_request(super::disk::OFFLINE)),
    }
}

pub fn storage_busy(app: &AppHandle, server_id: &str) -> bool {
    app.state::<Storage>().service.as_ref().is_some_and(|storage| storage.busy(server_id))
}

impl SaveService {
    /// Switches to the stored save `id`. `still` keeps starts of the server away until its files are in place.
    /// Returns what went wrong after the switch itself, such as a start that was refused.
    pub(super) async fn switch(
        &self,
        app: &AppHandle,
        server: &Server,
        id: &str,
        by: &Switcher,
        still: WakeClaim,
    ) -> Result<String> {
        let machines = &app.state::<Machines>().service;
        let _awake = server.machine_id.as_deref().map(|machine| machines.hold(machine));
        // Checked first, so a server is not stopped for a save that is gone.
        let (shelf, mut saves) = self.shelf(app, &server.id).await?;
        saves.stored(id)?;
        shelf.known()?;

        let running = matches!(rest(app, server).await?, Rest::Running);
        if running {
            if !by.restart {
                return Err(Error::conflict("The server is running; it has to restart to change its save."));
            }
            // Others may hold what it needs by now: better to keep it running than to leave it stopped.
            let plan = app.state::<Room>().service.plan(server, starter(by)).await?;
            if let Decision::Refuse(refusal) = plan.decision {
                return Err(refusal.error());
            }
            self.jobs.stage(&server.id, SaveStage::Stopping);
            self.stop(app, server, by).await?;
        }
        let moved = async {
            self.wait_for_backup(app, &server.id).await?;
            if !matches!(rest(app, server).await?, Rest::Stopped) {
                return Err(Error::conflict("The server was started meanwhile; the save was not changed."));
            }
            self.jobs.stage(&server.id, SaveStage::Moving);
            shelf.repair(&mut saves).await?;
            shelf.exchange(&app.state::<Servers>().service, &mut saves, id).await
        };
        let moved = moved.await;
        drop(still);
        if !running {
            return moved.map(|()| String::new());
        }
        self.jobs.stage(&server.id, SaveStage::Starting);
        let started = self.start(app, &server.id, by).await;
        match (moved, started) {
            (Ok(()), Ok(())) => Ok(String::new()),
            (Ok(()), Err(error)) => Ok(error.message().to_owned()),
            (Err(error), started) => {
                if let Err(start) = started {
                    log::warn(&format!("server {} not started after a failed switch: {}", server.id, start.message()));
                }
                Err(error)
            }
        }
    }

    async fn stop(&self, app: &AppHandle, server: &Server, by: &Switcher) -> Result<()> {
        let (servers, machines) = (&app.state::<Servers>().service, &app.state::<Machines>().service);
        app.state::<Lifecycle>().restarts.cancel(&server.id);
        app.state::<Jobs>().service.decided(&server.id).await;
        servers.stop(server, false, machines).await?;
        app.state::<Bridges>().service.owner_decided(&server.id);
        servers.note(server, machines, ConsoleEvent::Stop, &by.actor.user.name);
        let machine = server.machine_id.as_deref().unwrap_or_default();
        let down = async {
            loop {
                let run = machines.live().server_run(machine, &server.id).flatten();
                if run.is_some_and(|run| matches!(run.phase, RunPhase::Offline | RunPhase::Failed)) {
                    return;
                }
                sleep(POLL).await;
            }
        };
        let stopped = timeout(STOP_LIMIT, down).await;
        // A crash while it stops must not bring it back in the middle of the exchange.
        app.state::<Lifecycle>().restarts.cancel(&server.id);
        stopped.map_err(|_| Error::bad_request("The server did not stop in time, so its save was not changed."))
    }

    /// The backup after a stop reads the save that is about to leave.
    async fn wait_for_backup(&self, app: &AppHandle, server_id: &str) -> Result<()> {
        if !storage_busy(app, server_id) {
            return Ok(());
        }
        self.jobs.stage(server_id, SaveStage::Backup);
        let ended = async {
            while storage_busy(app, server_id) {
                sleep(POLL).await;
            }
        };
        let late = "A backup of this server did not end, so its save was not changed.";
        timeout(BACKUP_LIMIT, ended).await.map_err(|_| Error::bad_request(late))
    }

    async fn start(&self, app: &AppHandle, server_id: &str, by: &Switcher) -> Result<()> {
        // Read again: the switch may have changed its variables.
        let server = app.state::<Servers>().service.find(server_id).await?.ok_or_else(Error::not_found)?;
        let room = &app.state::<Room>().service;
        if let Err(error) = room.start(&server, starter(by)).await {
            // Someone else may have started it as soon as its files were in place.
            let run = app.state::<Servers>().service.run(&server, &app.state::<Machines>().service).await?;
            if !room.starting(server_id) && !run.is_some_and(|run| run.is_up()) {
                return Err(error);
            }
        }
        if let Some(machine) = server.machine_id.as_deref() {
            let hold = app.state::<Machines>().service.hold(machine);
            tokio::spawn(async move {
                sleep(SETTLE).await;
                drop(hold);
            });
        }
        Ok(())
    }
}

fn starter(by: &Switcher) -> Starter {
    Starter { name: by.actor.user.name.clone(), actor: Some(by.actor.clone()), create_machine: false, restart: None }
}
