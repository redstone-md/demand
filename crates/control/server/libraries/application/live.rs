//! The servers of a library on their real machines: what each does now, and one start, with the servers it
//! stops, through the usual start and stop.

use std::sync::Mutex;
use std::time::Duration;

use async_trait::async_trait;
use demand_protocol::container_memory_mb;
use tokio::time::{Instant, sleep, timeout};
use voltrs::{AppHandle, Error, Result, log};

use super::admission::{Fleet, Launch};
use crate::access::domain::{Actor, Capability};
use crate::app::now_ms;
use crate::bridges::Bridges;
use crate::games::Games;
use crate::libraries::Libraries;
use crate::libraries::domain::{Holding, Library, Member};
use crate::lifecycle::Lifecycle;
use crate::lifecycle::application::NO_CLOUD_RIGHT;
use crate::lifecycle::domain::current_count;
use crate::machines::Machines;
use crate::machines::application::{Hold, MachineService};
use crate::machines::domain::{ConsoleEvent, DEFAULT_OVERHEAD_MB, RunPhase, ServerRun};
use crate::servers::Servers;
use crate::servers::application::{ServerService, WakeClaim};
use crate::servers::domain::Server;
use crate::storage::Storage;

const POLL: Duration = Duration::from_millis(250);
/// A stop sends the egg's command, then kills after its grace period.
const STOP_LIMIT: Duration = Duration::from_secs(5 * 60);
/// A start the agent says nothing about for this long went nowhere, and its place is free again.
const SILENCE_LIMIT: Duration = Duration::from_secs(60);
const MIB: u64 = 1024 * 1024;

/// Who asks for a start.
#[derive(Clone)]
pub struct Starter {
    /// The name consoles show.
    pub name: String,
    /// `None` for a player at a bridge or a restart after a crash: the owner set those up, so they act for them.
    pub actor: Option<Actor>,
    /// Whether a start without an actor may create a cloud machine, as the owner allowed the bridge.
    pub create_machine: bool,
    /// Which attempt this is, such as `1/3`, when the server is started again after a crash.
    pub restart: Option<String>,
}

impl Starter {
    /// What the console calls the start.
    fn event(&self) -> ConsoleEvent {
        match (&self.restart, &self.actor) {
            (Some(_), _) => ConsoleEvent::Restart,
            (None, Some(_)) => ConsoleEvent::Start,
            (None, None) => ConsoleEvent::Join,
        }
    }

    /// Whether the start may create a cloud machine. It is billed to the owner, so only they, someone managing
    /// their clouds, or a bridge they allowed to creates one.
    fn may_create(&self, server: &Server) -> bool {
        match &self.actor {
            Some(actor) => actor.can(&server.owner_id, Capability::CloudsManage, None),
            None => self.create_machine,
        }
    }

    fn can(&self, server: &Server, capability: Capability) -> bool {
        self.actor.as_ref().is_none_or(|actor| actor.can(&server.owner_id, capability, Some(&server.id)))
    }
}

pub struct LiveFleet {
    app: AppHandle,
    by: Starter,
    /// Shows the server as waking while others stop for it; given up right before it is started.
    claim: Mutex<Option<WakeClaim>>,
    /// Keeps the server's machine awake meanwhile, when it is a cloud machine the stopping servers share.
    hold: Mutex<Option<Hold>>,
}

impl LiveFleet {
    pub fn new(app: AppHandle, by: Starter) -> Self {
        Self { app, by, claim: Mutex::default(), hold: Mutex::default() }
    }

    fn servers(&self) -> &ServerService {
        &self.app.state::<Servers>().service
    }

    fn machines(&self) -> &MachineService {
        &self.app.state::<Machines>().service
    }

    async fn find(&self, id: &str) -> Result<Server> {
        self.servers().find(id).await?.ok_or_else(Error::not_found)
    }

    async fn run(&self, id: &str) -> Result<Option<ServerRun>> {
        self.servers().run(&self.find(id).await?, self.machines()).await
    }

    fn holding(&self, server: &Server, run: Option<&ServerRun>) -> Holding {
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

    async fn tell_bridges(&self, server: &Server) {
        if let Err(error) = self.app.state::<Bridges>().service.server_changed(&server.id, None).await {
            log::error(&format!("server {}: bridges not told of its start: {}", server.id, error.message()));
        }
    }
}

#[async_trait]
impl Fleet for LiveFleet {
    async fn members(&self, library: &Library) -> Result<Vec<Member>> {
        let mut members = Vec::new();
        for id in self.app.state::<Libraries>().service.server_ids(&library.id).await? {
            let Some(server) = self.servers().find(&id).await? else { continue };
            let run = self.servers().run(&server, self.machines()).await?;
            let shares = library.machine_id.is_some() && library.machine_id == server.machine_id;
            members.push(Member {
                memory_mb: if shares { container_memory_mb(server.memory_mb) } else { 0 },
                holding: self.holding(&server, run.as_ref()),
                may_stop: library.open_swap || self.by.can(&server, Capability::ServerPower),
                may_see: self.by.can(&server, Capability::ServerView),
                id: server.id,
                name: server.name,
            });
        }
        Ok(members)
    }

    async fn memory(&self, library: &Library, server: &Server) -> Result<Option<(u32, u32)>> {
        let Some(machine_id) = library.machine_id.as_deref() else { return Ok(None) };
        if server.machine_id.as_deref() != Some(machine_id) {
            return Ok(None);
        }
        let Some(machine) = self.machines().get(machine_id).await? else { return Ok(None) };
        let total = u32::try_from(machine.facts.memory_bytes / MIB).unwrap_or(u32::MAX);
        if total == 0 {
            return Ok(None);
        }
        let own = self.app.state::<Libraries>().service.server_ids(&library.id).await?;
        // Servers of no or another library cannot be stopped for this start, so what they run on is taken.
        let mut others = 0u32;
        for other in self.servers().placed_on(machine_id).await?.iter().filter(|other| !own.contains(&other.id)) {
            let run = self.machines().live().server_run(machine_id, &other.id).flatten();
            if self.holding(other, run.as_ref()) != Holding::Off {
                others = others.saturating_add(container_memory_mb(other.memory_mb));
            }
        }
        let room = total.saturating_sub(DEFAULT_OVERHEAD_MB).saturating_sub(others);
        Ok(Some((room, container_memory_mb(server.memory_mb))))
    }

    async fn check(&self, server: &Server) -> Result<()> {
        if self.app.state::<Storage>().service.as_ref().is_some_and(|storage| storage.busy(&server.id)) {
            return Err(Error::conflict("A backup or restore of this server is running; start it when it ends."));
        }
        self.app.state::<Lifecycle>().ondemand.not_releasing(&server.id)?;
        // A server to be placed first is checked by its wake, but one with no machine at all gets no room from
        // the servers that would stop for it.
        if self.servers().needs_placement(server, self.machines()).await? {
            return if server.machine_id.is_none() { self.may_place(server).await } else { Ok(()) };
        }
        let egg = self.app.state::<Games>().catalog.egg(&server.egg_id).await?;
        self.servers().can_start(server, egg.as_ref(), self.machines()).await
    }

    async fn begin(&self, server: &Server) {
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
        self.check(&server).await?;
        lock(&self.claim).take();
        let (servers, machines) = (self.servers(), self.machines());
        if servers.needs_placement(&server, machines).await? {
            self.may_place(&server).await?;
            let may_create = self.by.may_create(&server);
            self.app.state::<Lifecycle>().ondemand.wake(&server, &self.by.name, self.by.event(), may_create).await?;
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
        lock(&self.claim).take();
        lock(&self.hold).take();
        self.tell_bridges(server).await;
    }
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}
