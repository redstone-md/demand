//! Starting a crashed server again, when its owner asked for it: after its backup, if it takes one, and only
//! while it is still failed. It takes only free room: nothing else stops for it. Any
//! power button, a deleted server or a release cancels it.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock, PoisonError, Weak};
use std::time::Duration;

use voltrs::prelude::*;
use voltrs::{AppHandle, log};

use crate::app::now_ms;
use crate::bridges::Bridges;
use crate::jobs::Jobs;
use crate::jobs::domain::{Job, JobKind};
use crate::lifecycle::Lifecycle;
use crate::lifecycle::domain::{MAX_RESTARTS, WINDOW_MS, next_restart};
use crate::machines::Machines;
use crate::machines::application::{Hold, StopObserver};
use crate::machines::domain::{ConsoleEvent, RunPhase};
use crate::notifications::{Event, Notifications, Notifier, What};
use crate::room::Room;
use crate::room::application::Starter;
use crate::servers::Servers;
use crate::servers::domain::Server;
use crate::storage::Storage;

const ACTOR: &str = "Demand";
/// Between the crash and the restart: enough for a port or a lock file to be let go, and to press Cancel.
const PAUSE: Duration = Duration::from_secs(10);
const POLL: Duration = Duration::from_secs(1);
/// How long the machine stays held after the start was sent, for its agent to report the server starting.
const SETTLE: Duration = Duration::from_secs(30);

/// Automatic restarts of a server, for its page.
#[model]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RestartView {
    /// One is on its way: it waits for the pause or the backup after the crash.
    pub pending: bool,
    /// The attempt on its way or made last, from 1.
    pub attempt: u32,
    pub max: u32,
    /// It crashed again after the last attempt, so it stays failed.
    pub gave_up: bool,
    /// Other servers took its memory or its place, so it was not restarted.
    pub no_room: bool,
}

#[derive(Default)]
struct Track {
    /// Unix milliseconds of the restarts made.
    made: Vec<i64>,
    gave_up: bool,
    no_room: bool,
    /// The restart on its way, by its number, with the hold that keeps the machine awake for it.
    pending: Option<(u64, Hold)>,
}

/// Kept in memory: after a restart of the control plane the count starts again. A restart on its way then is
/// on record and made by `jobs`.
pub struct RestartService {
    tracks: Mutex<HashMap<String, Track>>,
    /// Restarts someone asked for, by server, with their number.
    pub(super) planned: Mutex<HashMap<String, u64>>,
    pub(super) numbers: AtomicU64,
    pub(super) app: OnceLock<AppHandle>,
    pub(super) me: Weak<RestartService>,
}

impl RestartService {
    pub fn new() -> Arc<Self> {
        Arc::new_cyclic(|me| Self {
            tracks: Mutex::default(),
            planned: Mutex::default(),
            numbers: AtomicU64::new(0),
            app: OnceLock::new(),
            me: me.clone(),
        })
    }

    pub fn attach(&self, app: AppHandle) {
        let _ = self.app.set(app);
    }

    /// Drops a restart on its way and the count of earlier ones: someone decided about the server.
    pub fn cancel(&self, server_id: &str) {
        self.lock().remove(server_id);
        self.lock_planned().remove(server_id);
    }

    /// Whether the server is about to be started again, after a crash or because someone asked.
    pub fn pending(&self, server_id: &str) -> bool {
        self.planned(server_id) || self.lock().get(server_id).is_some_and(|track| track.pending.is_some())
    }

    pub fn view(&self, server_id: &str) -> Option<RestartView> {
        let tracks = self.lock();
        let track = tracks.get(server_id)?;
        let pending = track.pending.is_some();
        let made = track.made.iter().filter(|at| now_ms() - **at < WINDOW_MS).count();
        let attempt = (made + usize::from(pending)) as u32;
        let max = MAX_RESTARTS as u32;
        Some(RestartView { pending, attempt, max, gave_up: track.gave_up, no_room: track.no_room })
    }

    async fn crashed(&self, machine_id: &str, server_id: &str, hold: Hold) -> Result<()> {
        let Some(app) = self.app.get() else { return Ok(()) };
        let Some(server) = self.still_on(app, machine_id, server_id).await? else { return Ok(()) };
        if !server.auto_restart {
            tell(app, server_id, What::Crashed { restart: None });
            return Ok(());
        }
        let machines = &app.state::<Machines>().service;
        let number = self.numbers.fetch_add(1, Ordering::Relaxed);
        let attempt = {
            let mut tracks = self.lock();
            let track = tracks.entry(server_id.to_owned()).or_default();
            track.made.retain(|at| now_ms() - *at < WINDOW_MS);
            let attempt = next_restart(&track.made, now_ms());
            track.gave_up = attempt.is_none();
            track.no_room = false;
            track.pending = attempt.map(|_| (number, hold));
            attempt
        };
        let servers = &app.state::<Servers>().service;
        let Some(attempt) = attempt else {
            servers.note_detail(&server, machines, ConsoleEvent::GaveUp, &MAX_RESTARTS.to_string(), ACTOR);
            log::info(&format!("server {server_id} keeps crashing: not restarted again"));
            tell(app, server_id, What::GaveUp { attempts: MAX_RESTARTS });
            return Ok(());
        };
        // Its bridge keeps the players it can, now that the server comes back.
        app.state::<Bridges>().service.server_changed(server_id, None).await?;
        tell(app, server_id, What::Crashed { restart: Some((attempt, MAX_RESTARTS)) });
        let by = Starter {
            name: ACTOR.into(),
            actor: None,
            create_machine: false,
            restart: Some(format!("{attempt}/{MAX_RESTARTS}")),
        };
        let job = Job::start(JobKind::Restart, server_id, &by);
        app.state::<Jobs>().service.keep(job, self.start_again(app, machine_id, server_id, number, by)).await
    }

    /// Makes restart `number` after the pause and the backup, if it is still wanted then.
    async fn start_again(
        &self,
        app: &AppHandle,
        machine_id: &str,
        server_id: &str,
        number: u64,
        by: Starter,
    ) -> Result<()> {
        let machines = &app.state::<Machines>().service;
        tokio::time::sleep(PAUSE).await;
        while self.is_pending(server_id, number) && storage_busy(app, server_id) {
            tokio::time::sleep(POLL).await;
        }
        let Some(_hold) = self.take(server_id, number) else { return Ok(()) };
        // The owner may have moved, released or changed the server meanwhile.
        let still = self.wanted(app, machine_id, server_id).await?;
        let failed = machines.live().server_run(machine_id, server_id).flatten();
        let failed = failed.is_some_and(|run| run.phase == RunPhase::Failed);
        let free = app.state::<Lifecycle>().ondemand.not_releasing(server_id).is_ok();
        let (Some(server), true, true) = (still, failed, free) else { return Ok(()) };
        let attempt = by.restart.clone().unwrap_or_default();
        let room = &app.state::<Room>().service;
        if !room.has_room(&server, by.clone()).await? {
            self.no_room(server_id);
            tell(app, server_id, What::NoRoom);
            log::info(&format!("server {server_id} not restarted after a crash: there is no room for it"));
            return Ok(());
        }
        room.start(&server, by).await?;
        log::info(&format!("server {server_id} restarted after a crash ({attempt})"));
        tokio::time::sleep(SETTLE).await;
        Ok(())
    }

    /// The server if it is still on `machine_id` and its owner wants it restarted.
    async fn wanted(&self, app: &AppHandle, machine_id: &str, server_id: &str) -> Result<Option<Server>> {
        Ok(self.still_on(app, machine_id, server_id).await?.filter(|server| server.auto_restart))
    }

    async fn still_on(&self, app: &AppHandle, machine_id: &str, server_id: &str) -> Result<Option<Server>> {
        let server = app.state::<Servers>().service.find(server_id).await?;
        Ok(server.filter(|server| server.machine_id.as_deref() == Some(machine_id)))
    }

    fn is_pending(&self, server_id: &str, number: u64) -> bool {
        let tracks = self.lock();
        tracks.get(server_id).and_then(|track| track.pending.as_ref()).is_some_and(|(pending, _)| *pending == number)
    }

    /// Ends the wait of restart `number` and counts it, handing over its hold; `None` when it was cancelled.
    fn take(&self, server_id: &str, number: u64) -> Option<Hold> {
        let mut tracks = self.lock();
        let track = tracks.get_mut(server_id)?;
        let (_, hold) = track.pending.take_if(|(pending, _)| *pending == number)?;
        track.made.push(now_ms());
        Some(hold)
    }

    /// The restart just taken was not made: other servers have the room.
    fn no_room(&self, server_id: &str) {
        if let Some(track) = self.lock().get_mut(server_id) {
            track.made.pop();
            track.no_room = true;
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<String, Track>> {
        self.tracks.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl StopObserver for RestartService {
    fn stopped(&self, machine_id: &str, server_id: &str, before: RunPhase, after: RunPhase, hold: Hold) {
        if let (RunPhase::Installing, RunPhase::Failed, Some(app)) = (before, after, self.app.get()) {
            tell(app, server_id, What::InstallFailed);
        }
        // A failed install fails the same way again; a stop someone asked for ends as `Offline`.
        let ran = matches!(before, RunPhase::Starting | RunPhase::Online);
        let (Some(me), true) = (self.me.upgrade(), ran && after == RunPhase::Failed && !self.planned(server_id)) else {
            return;
        };
        let (machine_id, server_id) = (machine_id.to_owned(), server_id.to_owned());
        tokio::spawn(async move {
            if let Err(error) = me.crashed(&machine_id, &server_id, hold).await {
                log::error(&format!("server {server_id}: not restarted after its crash: {}", error.message()));
            }
        });
    }
}

fn tell(app: &AppHandle, server_id: &str, what: What) {
    app.state::<Notifications>().service.tell(Event::server(server_id, what));
}

pub(super) fn storage_busy(app: &AppHandle, server_id: &str) -> bool {
    app.state::<Storage>().service.as_ref().is_some_and(|storage| storage.busy(server_id))
}
