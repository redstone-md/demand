//! The steps of a wake and a release, done through the other modules' services.

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use demand_protocol::v1::{ControlMessage, RemoveServer, control_message};
use voltrs::{AppHandle, Error, Result, StatusCode, log};

use super::release::ReleaseSteps;
use super::wake::{Follow, Placed, WakeSteps};
use crate::app::now_ms;
use crate::auth::domain::User;
use crate::bridges::Bridges;
use crate::clouds::Clouds;
use crate::clouds::application::{Placement, choose};
use crate::clouds::domain::Market;
use crate::games::Games;
use crate::lifecycle::domain::Stage;
use crate::machines::Machines;
use crate::machines::application::{Hold, MachineService};
use crate::machines::domain::{ConsoleEvent, ConsoleLine, RunPhase};
use crate::servers::Servers;
use crate::servers::application::ServerService;
use crate::servers::domain::Server;
use crate::storage::Storage;
use crate::storage::application::BackupServer;

const POLL: Duration = Duration::from_secs(2);
/// A stop sends the egg's command, then kills after its grace period.
const STOP_LIMIT: Duration = Duration::from_secs(5 * 60);
/// Creating a cloud machine, its first boot, Docker and the agent download.
const BOOT_LIMIT: Duration = Duration::from_secs(15 * 60);
/// Pulling the image and the first install of a large modpack.
const START_LIMIT: Duration = Duration::from_secs(20 * 60);
/// A start the agent says nothing about for this long went nowhere.
const SILENCE_LIMIT: Duration = Duration::from_secs(2 * 60);
/// The job's hold on the machine ends just after the job; a delete waits that long at most.
const DELETE_TRIES: u32 = 10;

/// One run of the cycle on behalf of the server's owner; `actor` is who the console names for the start.
pub struct Live {
    pub app: AppHandle,
    pub owner: User,
    pub actor: String,
    /// The owner's placement lock: two wakes must not both count the same free memory on an own machine.
    pub placing: Arc<tokio::sync::Mutex<()>>,
}

impl Live {
    fn servers(&self) -> &ServerService {
        &self.app.state::<Servers>().service
    }

    fn machines(&self) -> &MachineService {
        &self.app.state::<Machines>().service
    }

    fn backup_server(server: &Server) -> BackupServer {
        BackupServer { id: server.id.clone(), owner_id: server.owner_id.clone(), machine_id: server.machine_id.clone() }
    }

    /// Tells bridges and game machines where the server runs now.
    pub async fn moved(&self, server_id: &str, previous: Option<&str>) {
        if let Err(error) = self.app.state::<Bridges>().service.server_changed(server_id, previous).await {
            log::error(&format!("server {server_id}: bridges not told of its machine: {}", error.message()));
        }
    }

    fn console(&self, machine_id: &str, server_id: &str, event: ConsoleEvent, stage: Stage, detail: &str) {
        let text = if detail.is_empty() { stage.label().to_owned() } else { format!("{}: {detail}", stage.label()) };
        let line = ConsoleLine::system(now_ms(), event, text, Some("Demand"));
        self.machines().live().console_note(machine_id, server_id, line);
    }

    /// Deletes a cloud machine, waiting out the hold its last backup keeps for a moment after it ends.
    async fn delete(&self, machine_id: &str) -> Result<()> {
        for _ in 0..DELETE_TRIES {
            match self.machines().release(machine_id).await {
                Err(error) if error.status() == StatusCode::CONFLICT => tokio::time::sleep(POLL).await,
                Err(error) if error.status() == StatusCode::NOT_FOUND => return Ok(()),
                other => return other,
            }
        }
        Err(Error::conflict("The machine stayed busy; delete it from Clouds."))
    }
}

#[async_trait]
impl ReleaseSteps for Live {
    type Guard = Hold;

    fn hold(&self, machine_id: &str) -> Hold {
        self.machines().hold(machine_id)
    }

    async fn stop(&self, server: &Server, machine_id: &str) -> Result<()> {
        self.servers().stop(server, false, self.machines()).await?;
        let stopped = tokio::time::timeout(STOP_LIMIT, async {
            loop {
                match self.machines().live().server_run(machine_id, &server.id) {
                    Some(Some(run)) if !matches!(run.phase, RunPhase::Offline | RunPhase::Failed) => {}
                    _ => return,
                }
                tokio::time::sleep(POLL).await;
            }
        });
        stopped.await.map_err(|_| Error::bad_request("The server did not stop in time."))
    }

    async fn backup(&self, server: &Server, _machine_id: &str, guard: Hold) -> Result<()> {
        let storage = self.app.state::<Storage>().service()?;
        storage.backup_and_wait(&Self::backup_server(server), guard).await
    }

    async fn may_delete(&self, server: &Server, machine_id: &str) -> Result<bool> {
        self.servers().owns_machine(server, machine_id, self.machines()).await
    }

    async fn still_stopped(&self, server: &Server, machine_id: &str) -> Result<bool> {
        let run = self.machines().live().server_run(machine_id, &server.id).flatten();
        Ok(run.is_none_or(|run| matches!(run.phase, RunPhase::Offline | RunPhase::Failed)))
    }

    async fn delete_machine(&self, _server: &Server, machine_id: &str) -> Result<()> {
        self.delete(machine_id).await
    }

    async fn free_slot(&self, server: &Server, machine_id: &str) -> Result<()> {
        let remove = control_message::Body::RemoveServer(RemoveServer { id: server.id.clone() });
        self.machines().send(machine_id, ControlMessage { body: Some(remove) }).await
    }

    async fn unassign(&self, server: &Server, machine_id: &str) -> Result<()> {
        self.servers().unassign(&server.id, machine_id).await?;
        self.moved(&server.id, Some(machine_id)).await;
        Ok(())
    }

    fn note(&self, server: &Server, machine_id: &str, stage: Stage, detail: &str) {
        self.console(machine_id, &server.id, ConsoleEvent::Release, stage, detail);
    }
}

#[async_trait]
impl WakeSteps for Live {
    type Guard = Hold;

    fn hold(&self, machine_id: &str) -> Hold {
        self.machines().hold(machine_id)
    }

    async fn place(&self, server: &Server) -> Result<Placed> {
        // A wake cut short by a restart, or a released server moved to a chosen machine: restore there.
        if let Some(machine_id) = server.machine_id.as_deref().filter(|_| server.restore_pending)
            && self.machines().exists(machine_id).await?
        {
            let created = self.servers().owns_machine(server, machine_id, self.machines()).await?;
            self.machines().rouse(machine_id).await?;
            return Ok(Placed { machine_id: machine_id.to_owned(), created, reused: true });
        }
        // From reading the free memory until the assignment is stored, so it counts for the next wake.
        let _placing = self.placing.lock().await;
        let own = self.servers().own_candidates(server, self.machines()).await?;
        // Within budget: accounts whose entered credits are used up offer nothing, or refuse outright.
        let quotes = match &self.app.state::<Clouds>().service {
            Some(clouds) => clouds.affordable(&self.owner.id).await?,
            None => Vec::new(),
        };
        let market = if server.auto_spot { Market::Spot } else { Market::OnDemand };
        let placed = match choose(&own, &quotes, server.memory_mb, market) {
            Some(Placement::Own(machine)) => {
                Placed { machine_id: machine.machine_id.clone(), created: false, reused: false }
            }
            Some(Placement::Cloud(quote)) => {
                log::info(&format!(
                    "server {}: creating a {} {} machine in {} ({})",
                    server.id,
                    market.as_str(),
                    quote.machine_type,
                    quote.account_name,
                    quote.region
                ));
                let (owner, spot) = (&self.owner.id, server.auto_spot);
                let machine_id = self.machines().provision(owner, &server.name, server.memory_mb, spot).await?;
                Placed { machine_id, created: true, reused: false }
            }
            None => {
                return Err(Error::bad_request(format!(
                    "Neither your machines offered to automatic placement nor your clouds have room for {} MiB.",
                    server.memory_mb
                )));
            }
        };
        if let Err(error) = self.servers().assign(&server.id, &placed.machine_id).await {
            // Unrecorded, a new machine would bill with nothing pointing at it.
            if placed.created
                && let Err(cleanup) = self.delete(&placed.machine_id).await
            {
                log::error(&format!("machine {} left running: {}", placed.machine_id, cleanup.message()));
            }
            return Err(error);
        }
        self.moved(&server.id, None).await;
        Ok(placed)
    }

    async fn wait_ready(&self, machine_id: &str) -> Result<()> {
        self.machines().wait_connected(machine_id, BOOT_LIMIT).await
    }

    async fn has_backup(&self, server: &Server) -> Result<bool> {
        match self.app.state::<Storage>().service.as_ref() {
            Some(storage) => storage.has_snapshots(&Self::backup_server(server)).await,
            None => Ok(false),
        }
    }

    async fn restore(&self, server: &Server, guard: Hold) -> Result<()> {
        let storage = self.app.state::<Storage>().service()?;
        storage.restore_and_wait(&Self::backup_server(server), guard).await
    }

    async fn restored(&self, server: &Server) -> Result<()> {
        self.servers().restored(&server.id).await
    }

    async fn undo(&self, server: &Server, placed: &Placed) -> Result<()> {
        if placed.created {
            self.delete(&placed.machine_id).await?;
        } else if placed.reused {
            // Still the server's machine, marked to restore at the next start; it only sleeps.
            self.rest(&placed.machine_id);
            return Ok(());
        }
        self.servers().unassign(&server.id, &placed.machine_id).await?;
        self.moved(&server.id, Some(&placed.machine_id)).await;
        Ok(())
    }

    fn rest(&self, machine_id: &str) {
        self.machines().rest(machine_id);
    }

    async fn start(&self, server: &Server) -> Result<()> {
        let egg = self.app.state::<Games>().catalog.egg(&server.egg_id).await?;
        self.servers().start(server, egg.as_ref(), self.machines()).await?;
        self.servers().note(server, self.machines(), ConsoleEvent::Start, &self.actor);
        Ok(())
    }

    fn phase(&self, server: &Server) -> Option<RunPhase> {
        let machine_id = server.machine_id.as_deref()?;
        Some(self.machines().live().server_run(machine_id, &server.id)??.phase)
    }

    fn follow(&self) -> Follow {
        Follow { every: POLL, limit: START_LIMIT, silence: SILENCE_LIMIT }
    }

    fn note(&self, server: &Server, stage: Stage, detail: &str) {
        if let Some(machine_id) = server.machine_id.as_deref() {
            self.console(machine_id, &server.id, ConsoleEvent::Wake, stage, detail);
        }
    }
}
