//! The on-demand cycle: a server with nobody on it is released (backed up, its machine given back), and
//! a player's knock or the Start button wakes it again on a new machine with its backup restored.

mod interruption;
mod journal;
mod live;
mod place;
mod release;
#[cfg(test)]
mod tests;
mod wake;

use std::collections::HashMap;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, OnceLock, PoisonError, Weak};

use voltrs::{AppHandle, Error, Result, log};

use journal::Journal;
use live::Live;
pub use place::NO_CLOUD_RIGHT;

use crate::auth::Auth;
use crate::games::Games;
use crate::jobs::Jobs;
use crate::jobs::domain::{Job, JobKind};
use crate::lifecycle::domain::Activity;
use crate::machines::Machines;
use crate::machines::application::{Hold, StopObserver};
use crate::machines::domain::{ConsoleEvent, RunPhase};
use crate::room::application::Starter;
use crate::servers::Servers;
use crate::servers::application::{WakeClaims, check_eula};
use crate::servers::domain::{IdlePolicy, Server};
use crate::storage::Storage;

/// How long after start the unfinished wakes are swept.
const SWEEP_AFTER: std::time::Duration = std::time::Duration::from_secs(60);

pub struct OnDemandService {
    journal: Journal,
    /// Servers being released; a wake waits until the release ends.
    releasing: WakeClaims,
    /// Machines whose cloud takes them back, while their servers are being saved.
    interrupting: WakeClaims,
    /// One placement at a time per owner, so two wakes never count the same free memory.
    placing: Mutex<HashMap<String, Arc<tokio::sync::Mutex<()>>>>,
    /// Set at start: the other modules' services are read through it.
    app: OnceLock<AppHandle>,
    me: Weak<OnDemandService>,
}

impl OnDemandService {
    pub fn new() -> Arc<Self> {
        Arc::new_cyclic(|me| Self {
            journal: Journal::default(),
            releasing: WakeClaims::default(),
            interrupting: WakeClaims::default(),
            placing: Mutex::default(),
            app: OnceLock::new(),
            me: me.clone(),
        })
    }

    pub fn attach(&self, app: AppHandle) {
        let _ = self.app.set(app.clone());
        if let Ok(me) = self.me() {
            let machines = &app.state::<Machines>().service;
            machines.set_preemption_observer(me.clone());
            machines.add_stop_observer(me);
        }
        tokio::spawn(sweep(app));
    }

    /// The latest wake or release of the server, with its stages.
    pub fn activity(&self, server_id: &str) -> Option<Activity> {
        self.journal.get(server_id)
    }

    /// How long a wake in flight has run and how long one takes, in milliseconds, also for a server that has to
    /// be placed first. `None` for a plain start.
    pub fn wake_times(&self, server_id: &str, needs_placement: bool) -> Option<(i64, i64)> {
        self.journal.wake_times(server_id, needs_placement)
    }

    /// What a stop does to this server: `IdlePolicy::effective` with its backup settings.
    pub async fn policy(&self, server: &Server) -> Result<IdlePolicy> {
        let has_target = self.backup_outlives(server).await?;
        let on_own_machine = match server.machine_id.as_deref() {
            Some(id) => !self.app()?.state::<Machines>().service.is_cloud(id).await?,
            None => false,
        };
        Ok(IdlePolicy::effective(server.idle_policy, server.auto_placed, on_own_machine, has_target))
    }

    /// Whether the server's backups are there without its machine. A folder on a cloud machine goes with it, and
    /// one on an own machine does not reach a cloud.
    pub async fn backup_outlives(&self, server: &Server) -> Result<bool> {
        let app = self.app()?;
        let in_cloud = match server.machine_id.as_deref() {
            _ if server.auto_cloud => true,
            Some(id) => app.state::<Machines>().service.is_cloud(id).await?,
            None => false,
        };
        let storage = app.state::<Storage>();
        if in_cloud { storage.has_remote_target(&server.id).await } else { storage.has_target(&server.id).await }
    }

    /// Whether the Stop button releases the server: it runs on a cloud machine whose disk its policy does not
    /// keep. An own machine costs nothing asleep, so it keeps the files.
    pub async fn gives_back(&self, server: &Server) -> Result<bool> {
        let app = self.app()?;
        let machines = &app.state::<Machines>().service;
        let Some(machine_id) = server.machine_id.as_deref() else { return Ok(false) };
        let run = app.state::<Servers>().service.run(server, machines).await?;
        Ok(run.is_some_and(|run| matches!(run.phase, RunPhase::Online | RunPhase::Starting))
            && self.policy(server).await? == IdlePolicy::Release
            && app.state::<Servers>().service.owns_machine(server, machine_id, machines).await?)
    }

    /// Refuses a start while the server is being released: its machine may be deleted under it.
    pub fn not_releasing(&self, server_id: &str) -> Result<()> {
        if self.releasing.held(server_id) {
            return Err(Error::conflict("This server is being backed up and released; start it when that ends."));
        }
        Ok(())
    }

    /// Wakes a server that has to be placed first, in the background, for `by`. Refused while another wake of the same server runs, so two knocks or clicks never create two
    /// machines. Unless `by` may create one, it only uses machines the owner already has.
    pub async fn wake(&self, server: &Server, by: &Starter) -> Result<()> {
        let app = self.app()?.clone();
        self.not_releasing(&server.id)?;
        let egg = app.state::<Games>().catalog.egg(&server.egg_id).await?;
        if let Some(egg) = &egg {
            check_eula(server, egg)?;
        }
        let claim = app.state::<Servers>().service.claim_wake(&server.id);
        let claim = claim.ok_or_else(|| Error::conflict("This server is already being started."))?;
        let live = self.live(app, server, (&by.name, by.event()), by.may_create(server)).await?;
        let job = Job::start(JobKind::Wake, &server.id, by);
        let (me, server) = (self.me()?, server.clone());
        tokio::spawn(async move {
            let jobs = &live.app.state::<Jobs>().service;
            if let Err(error) = jobs.keep(job, wake::wake(&live, &me.journal, claim, &server)).await {
                log::error(&format!("wake of server {}: {}", server.id, error.message()));
            }
            // Bridges learn the server's state either way, so a failed wake does not stay "starting".
            live.moved(&server.id, None).await;
        });
        Ok(())
    }

    /// Releases an idle server in the background: stop, verified backup, then the machine goes.
    pub async fn release(&self, server: &Server) -> Result<()> {
        let app = self.app()?.clone();
        let claim = self.releasing.take(&server.id).ok_or_else(|| Error::conflict("The server is being released."))?;
        let live = self.live(app, server, ("Demand", ConsoleEvent::Start), false).await?;
        let (me, server) = (self.me()?, server.clone());
        tokio::spawn(async move {
            let released = live
                .app
                .state::<Jobs>()
                .service
                .keep(Job::release(&server.id), release::release(&live, &me.journal, &server));
            let released = released.await;
            drop(claim);
            // Bridges stop saying "saving", and a player who knocked meanwhile gets the server.
            live.moved(&server.id, None).await;
            match released {
                Ok(()) => log::info(&format!("server {} released", server.id)),
                Err(error) => log::error(&format!("release of server {}: {}", server.id, error.message())),
            }
        });
        Ok(())
    }

    async fn live(
        &self,
        app: AppHandle,
        server: &Server,
        (actor, event): (&str, ConsoleEvent),
        may_create: bool,
    ) -> Result<Live> {
        let owner = app.state::<Auth>().accounts.find(&server.owner_id).await?.ok_or_else(Error::not_found)?;
        let placing =
            self.placing.lock().unwrap_or_else(PoisonError::into_inner).entry(owner.id.clone()).or_default().clone();
        Ok(Live { app, owner, actor: actor.to_owned(), event, may_create, placing, older: AtomicBool::new(false) })
    }

    fn app(&self) -> Result<&AppHandle> {
        self.app.get().ok_or_else(|| Error::internal("the lifecycle is not started yet"))
    }

    fn me(&self) -> Result<Arc<OnDemandService>> {
        self.me.upgrade().ok_or_else(|| Error::internal("the lifecycle is shutting down"))
    }
}

/// What someone changes in the files during a release would go with the machine.
impl StopObserver for OnDemandService {
    fn may_change(&self, server_id: &str) -> Result<()> {
        if self.releasing.held(server_id) {
            return Err(Error::conflict("This server is being backed up and released; change its files after that."));
        }
        Ok(())
    }

    fn stopped(&self, _: &str, _: &str, _: RunPhase, _: RunPhase, _: Hold) {}
}

/// After a restart, a wake cut short left its machine up with nothing on it: let it sleep. The server keeps
/// its mark, so its next start restores before it runs.
async fn sweep(app: AppHandle) {
    // Agents reconnect and the clouds attach first; a machine whose agent reports a running server stays up.
    tokio::time::sleep(SWEEP_AFTER).await;
    let servers = &app.state::<Servers>().service;
    let pending = match servers.restore_pending().await {
        Ok(pending) => pending,
        Err(error) => return log::error(&format!("cannot list unfinished wakes: {}", error.message())),
    };
    let machines = &app.state::<Machines>().service;
    for server in &pending {
        let Some(machine_id) = server.machine_id.as_deref() else { continue };
        // Only a cloud machine made for this server alone; a shared one is left to its other servers.
        if servers.owns_machine(server, machine_id, machines).await.unwrap_or(false) {
            machines.rest(machine_id);
        }
    }
}
