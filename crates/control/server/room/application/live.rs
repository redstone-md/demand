//! Starts on real machines: where a server could go and who runs there now, and one start, with the servers it
//! stops, through the usual start and stop.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use async_trait::async_trait;
use tokio::time::{Instant, sleep, timeout};
use voltrs::{AppHandle, Error, Result, log};

use super::admission::{Fleet, Launch};
use super::sites::Look;
use super::starter::Starter;
use crate::app::now_ms;
use crate::bridges::Bridges;
use crate::games::Games;
use crate::jobs::Jobs;
use crate::jobs::domain::{Job, JobKind};
use crate::lifecycle::Lifecycle;
use crate::lifecycle::application::NO_CLOUD_RIGHT;
use crate::lifecycle::domain::current_count;
use crate::machines::Machines;
use crate::machines::application::{Hold, MachineService};
use crate::machines::domain::{ConsoleEvent, RunPhase, ServerRun};
use crate::moves::Moves;
use crate::room::Room;
use crate::room::domain::{Grounds, Holding, Target};
use crate::saves::Saves;
use crate::servers::Servers;
use crate::servers::application::{ServerService, WakeClaim, check_eula};
use crate::servers::domain::Server;
use crate::storage::Storage;

const POLL: Duration = Duration::from_millis(250);
/// A stop sends the egg's command, then kills after its grace period.
const STOP_LIMIT: Duration = Duration::from_secs(5 * 60);
/// A start the agent says nothing about for this long went nowhere, and its place is free again.
const SILENCE_LIMIT: Duration = Duration::from_secs(60);

pub struct LiveFleet {
    pub(super) app: AppHandle,
    pub(super) by: Starter,
    /// Shows the server as waking while others stop for it; given up right before it is started.
    claim: Mutex<Option<WakeClaim>>,
    /// Keeps the server's machine awake meanwhile, when it is a cloud machine the stopping servers share.
    hold: Mutex<Option<Hold>>,
    /// The machine the server was given for this start, taken back if it never gets that far.
    given: Mutex<Option<String>>,
    /// The start went through a wake, which ends only once the server is up or will not start.
    woke: AtomicBool,
    /// The record of a start that waits for other servers.
    job: Mutex<Option<String>>,
}

impl LiveFleet {
    pub fn new(app: AppHandle, by: Starter) -> Self {
        Self {
            app,
            by,
            claim: Mutex::default(),
            hold: Mutex::default(),
            given: Mutex::default(),
            woke: AtomicBool::new(false),
            job: Mutex::default(),
        }
    }

    pub(super) fn servers(&self) -> &ServerService {
        &self.app.state::<Servers>().service
    }

    pub(super) fn machines(&self) -> &MachineService {
        &self.app.state::<Machines>().service
    }

    async fn find(&self, id: &str) -> Result<Server> {
        self.servers().find(id).await?.ok_or_else(Error::not_found)
    }

    async fn run(&self, id: &str) -> Result<Option<ServerRun>> {
        self.servers().run(&self.find(id).await?, self.machines()).await
    }

    pub(super) fn holding(&self, server: &Server, run: Option<&ServerRun>) -> Holding {
        match run.map(|run| run.phase) {
            // On a machine that is offline nothing can be seen or stopped, so it holds no place.
            None | Some(RunPhase::Offline | RunPhase::Failed) => Holding::Off,
            Some(RunPhase::Waking | RunPhase::Installing | RunPhase::Starting) => Holding::Busy,
            Some(RunPhase::Stopping) => Holding::Stopping,
            Some(RunPhase::Online) => {
                let machine = server.machine_id.as_deref().unwrap_or_default();
                let players = self.machines().live().players_of(machine, &server.id);
                Holding::Online(current_count(players.as_ref(), now_ms()))
            }
        }
    }

    /// Refuses a start that would create a cloud machine nobody asking for it may pay for.
    async fn may_place(&self, server: &Server) -> Result<()> {
        if !self.by.may_create(server) && self.servers().needs_cloud(server, self.machines()).await? {
            return Err(Error::forbidden(NO_CLOUD_RIGHT));
        }
        Ok(())
    }

    /// Whether nothing holds the server's files, such as a backup that runs.
    fn at_rest(&self, server: &Server) -> Result<()> {
        if self.app.state::<Storage>().service.as_ref().is_some_and(|storage| storage.busy(&server.id)) {
            return Err(Error::conflict("A backup or restore of this server is running; start it when it ends."));
        }
        self.app.state::<Moves>().service.not_carrying(&server.id)?;
        self.app.state::<Saves>().service.not_moving(&server.id)?;
        self.app.state::<Lifecycle>().ondemand.not_releasing(&server.id)
    }

    /// Whether `server` could start now, room aside.
    async fn ready(&self, server: &Server) -> Result<()> {
        self.at_rest(server)?;
        if !self.servers().needs_placement(server, self.machines()).await? {
            let egg = self.app.state::<Games>().catalog.egg(&server.egg_id).await?;
            return self.servers().can_start(server, egg.as_ref(), self.machines()).await;
        }
        self.accepts_eula(server).await?;
        // One that has a machine may still get room there; its wake decides.
        if server.machine_id.is_none() { self.may_place(server).await } else { Ok(()) }
    }

    async fn accepts_eula(&self, server: &Server) -> Result<()> {
        let egg = self.app.state::<Games>().catalog.egg(&server.egg_id).await?;
        egg.map_or(Ok(()), |egg| check_eula(server, &egg))
    }

    async fn tell_bridges(&self, server: &Server) {
        if let Err(error) = self.app.state::<Bridges>().service.server_changed(&server.id, None).await {
            log::error(&format!("server {}: bridges not told of its start: {}", server.id, error.message()));
        }
    }
}

#[async_trait]
impl Fleet for LiveFleet {
    async fn grounds(&self, server: &Server) -> Result<Grounds> {
        let run = self.servers().run(server, self.machines()).await?;
        let rooms = &self.app.state::<Room>().service;
        let limit = rooms.of_server(&server.id).await?;
        let under_limit = match &limit {
            Some(limit) => rooms.server_ids(&limit.id).await?,
            None => Vec::new(),
        };
        let look = Look { server, limit: limit.as_ref(), under_limit: &under_limit };
        Ok(Grounds {
            server_id: server.id.clone(),
            holding: self.holding(server, run.as_ref()),
            max_running: limit.as_ref().map(|limit| usize::try_from(limit.max_running).unwrap_or(usize::MAX)),
            sites: self.sites(&look).await?,
        })
    }

    async fn check(&self, server: &Server, target: &Target) -> Result<()> {
        match target {
            Target::Own(_) => {
                self.at_rest(server)?;
                self.accepts_eula(server).await
            }
            Target::Current | Target::Placed | Target::Cloud => self.ready(server).await,
        }
    }

    async fn settle(&self, server: &Server, target: &Target) -> Result<Server> {
        let Target::Own(machine_id) = target else { return Ok(server.clone()) };
        let server = self.servers().assign(&server.id, machine_id).await?;
        *lock(&self.given) = Some(machine_id.clone());
        Ok(server)
    }

    async fn begin(&self, server: &Server) {
        let job = Job::start(JobKind::Swap, &server.id, &self.by);
        self.app.state::<Jobs>().service.begin(&job).await;
        *lock(&self.job) = Some(job.id);
        *lock(&self.claim) = self.servers().claim_wake(&server.id);
        *lock(&self.hold) = server.machine_id.as_deref().map(|id| self.machines().hold(id));
        self.tell_bridges(server).await;
    }

    async fn stop(&self, server_id: &str, makes_room_for: &Server) -> Result<()> {
        let server = self.find(server_id).await?;
        self.servers().stop(&server, false, self.machines()).await?;
        let name = &makes_room_for.name;
        self.servers().note_detail(&server, self.machines(), ConsoleEvent::Swap, name, &self.by.name);
        Ok(())
    }

    async fn stopped(&self, server_id: &str) -> Result<()> {
        let server = self.find(server_id).await?;
        let machine_id = server.machine_id.clone().unwrap_or_default();
        // An own machine that went offline says nothing about its servers; a cloud one was put to sleep.
        let sleeps = self.machines().is_cloud(&machine_id).await?;
        let down = async {
            loop {
                match self.machines().live().server_run(&machine_id, server_id) {
                    None if sleeps => return,
                    None => {}
                    Some(run) if self.holding(&server, run.as_ref()) == Holding::Off => return,
                    Some(_) => {}
                }
                sleep(POLL).await;
            }
        };
        timeout(STOP_LIMIT, down).await.map_err(|_| {
            Error::bad_request(format!("{} did not stop in time, so nothing was started in its place.", server.name))
        })
    }

    async fn launch(&self, server: &Server) -> Result<Launch> {
        // Read again: its settings may have changed while others stopped.
        let server = self.find(&server.id).await?;
        self.ready(&server).await?;
        lock(&self.given).take();
        lock(&self.claim).take();
        let (servers, machines) = (self.servers(), self.machines());
        if servers.needs_placement(&server, machines).await? {
            self.may_place(&server).await?;
            self.app.state::<Lifecycle>().ondemand.wake(&server, &self.by).await?;
            self.woke.store(true, Ordering::Relaxed);
            return Ok(Launch::Waking);
        }
        let egg = self.app.state::<Games>().catalog.egg(&server.egg_id).await?;
        servers.start(&server, egg.as_ref(), machines).await?;
        let detail = self.by.restart.as_deref().unwrap_or_default();
        servers.note_detail(&server, machines, self.by.event(), detail, &self.by.name);
        Ok(Launch::Started)
    }

    async fn settled(&self, server: &Server) {
        let before = self.run(&server.id).await.ok().flatten();
        let mut quiet_since = Instant::now();
        while quiet_since.elapsed() < SILENCE_LIMIT {
            if self.woke.load(Ordering::Relaxed) && !self.servers().waking(&server.id) {
                return;
            }
            // A read that fails says nothing about the start, so the place stays held.
            let Ok(run) = self.run(&server.id).await else {
                sleep(POLL).await;
                continue;
            };
            match run.as_ref().map(|run| run.phase) {
                // Its machine is on the way; the agent can only speak once it is up.
                Some(RunPhase::Waking) => quiet_since = Instant::now(),
                Some(RunPhase::Installing | RunPhase::Starting | RunPhase::Online) => return,
                Some(RunPhase::Failed) if run != before => return,
                _ => {}
            }
            sleep(POLL).await;
        }
    }

    async fn end(&self, server: &Server) {
        let job = lock(&self.job).take();
        if let Some(job) = job {
            self.app.state::<Jobs>().service.end(&job).await;
        }
        lock(&self.claim).take();
        lock(&self.hold).take();
        let given = lock(&self.given).take();
        if let Some(machine_id) = given
            && let Err(error) = self.servers().unassign(&server.id, &machine_id).await
        {
            log::error(&format!("server {} stays on machine {machine_id}: {}", server.id, error.message()));
        }
        self.tell_bridges(server).await;
    }
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}
