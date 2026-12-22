//! Use cases of moves: carrying a server's data to another machine, telling agents where servers live, and
//! keeping spare copies to go on from.

mod homes;
mod moving;
mod resume;
mod spare;
mod transfer;

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, OnceLock, PoisonError, Weak};
use std::time::Instant;

use async_trait::async_trait;
use demand_protocol::v1::{RemoveServer, control_message};
use voltrs::{AppHandle, Error, Result, log};

use spare::Spares;

use crate::app::now_ms;
use crate::machines::Machines;
use crate::machines::application::MachineService;
use crate::moves::domain::{COPY_MINUTES, CopyKind, HomeRecord, HomeRepository};
use crate::servers::Servers;
use crate::servers::application::ServerService;
use crate::servers::domain::{HomeBook, Server};

/// How far a copy is, in bytes that have to travel; a total of 0 while the machines compare what they hold.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Progress {
    pub done: u64,
    pub total: u64,
}

impl Progress {
    /// Whole percent, once it is known how much has to travel.
    pub fn percent(self) -> Option<u32> {
        (self.total > 0).then(|| u32::try_from(self.done.min(self.total) * 100 / self.total).unwrap_or(100))
    }
}

pub struct MoveService {
    homes: Arc<dyn HomeRepository>,
    /// Servers on their way to another machine, with how far each is.
    moving: Mutex<HashMap<String, Progress>>,
    spares: Spares,
    /// Servers whose owner agreed to start from a backup older than their last changes.
    permits: Mutex<HashSet<String>>,
    /// When machines were last seen leaving, and when the panel started: agents need a moment to come back.
    left_at: Mutex<HashMap<String, Instant>>,
    since: Instant,
    /// Set at start: the other modules' services are read through it.
    app: OnceLock<AppHandle>,
    me: Weak<MoveService>,
}

impl MoveService {
    pub fn new(homes: Arc<dyn HomeRepository>) -> Arc<Self> {
        Arc::new_cyclic(|me| Self {
            homes,
            moving: Mutex::default(),
            spares: Spares::default(),
            permits: Mutex::default(),
            left_at: Mutex::default(),
            since: Instant::now(),
            app: OnceLock::new(),
            me: me.clone(),
        })
    }

    pub fn attach(&self, app: AppHandle) {
        let _ = self.app.set(app);
    }

    /// How far the server's move to another machine is; `None` when it is not moving.
    pub fn progress(&self, server_id: &str) -> Option<Progress> {
        lock(&self.moving).get(server_id).copied()
    }

    /// Refuses what must wait for a move of the server's data to end.
    pub fn not_carrying(&self, server_id: &str) -> Result<()> {
        if lock(&self.moving).contains_key(server_id) {
            return Err(Error::conflict("This server is moving to another machine; try again when it is there."));
        }
        Ok(())
    }

    pub async fn home(&self, server_id: &str) -> Result<HomeRecord> {
        self.homes.get(server_id).await
    }

    pub async fn set_preferences(&self, server_id: &str, resume_alone: bool, copy_minutes: u32) -> Result<()> {
        if !COPY_MINUTES.contains(&copy_minutes) {
            return Err(Error::bad_request("Choose one of the listed times."));
        }
        self.homes.set_preferences(server_id, resume_alone, copy_minutes).await
    }

    /// Whether a server can go from machine `from` straight to `to` now. A cloud machine about to be made
    /// brings the agent of this version, so it is not asked for.
    pub fn can_carry(&self, from: &str, to: Option<&str>) -> bool {
        self.machines().is_ok_and(|machines| machines.copies(from) && to.is_none_or(|to| machines.copies(to)))
    }

    /// The owner chose another machine: the data stays where it is until the next start brings it over. Returns
    /// whether it will; an agent too old for it leaves the files behind, as before.
    pub async fn redirect(&self, before: &Server, after: &Server) -> Result<bool> {
        let (Some(old), Some(new)) = (before.machine_id.as_deref(), after.machine_id.as_deref()) else {
            return Ok(false);
        };
        if old == new {
            return Ok(false);
        }
        let home = self.homes.get(&after.id).await?;
        let origin = home.origin.as_deref().unwrap_or(old);
        if origin == new {
            // Back where the data still is.
            self.homes.set_origin(&after.id, None).await?;
            self.servers()?.restored(&after.id).await?;
            return Ok(false);
        }
        if !self.can_carry(origin, Some(new)) {
            return Ok(false);
        }
        self.homes.set_origin(&after.id, Some(origin)).await?;
        self.servers()?.assign(&after.id, new).await?;
        Ok(true)
    }

    /// Forgets a deleted server, and has its copies deleted wherever they are.
    pub async fn forget(&self, server_id: &str) -> Result<()> {
        let mut holders: Vec<String> =
            self.homes.copies(server_id).await?.into_iter().map(|copy| copy.machine_id).collect();
        holders.extend(self.homes.get(server_id).await?.origin);
        self.homes.forget_server(server_id).await?;
        for machine_id in holders {
            let remove = control_message::Body::RemoveServer(RemoveServer { id: server_id.to_owned() });
            // One that is offline keeps the files, as it keeps those of a server deleted meanwhile.
            let _ = self.machines()?.send(&machine_id, message(remove)).await;
        }
        Ok(())
    }

    /// Notes that a server's files change, in the background: the callers cannot wait.
    fn changed(&self, server_id: &str) {
        let (homes, server_id) = (self.homes.clone(), server_id.to_owned());
        tokio::spawn(async move {
            if let Err(error) = homes.set_changed(&server_id, now_ms()).await {
                log::error(&format!("server {server_id}: change not noted: {}", error.message()));
            }
        });
    }

    async fn machine_name(&self, machine_id: &str) -> Result<String> {
        let machine = self.machines()?.get(machine_id).await?;
        Ok(machine.map_or_else(|| "Its machine".to_owned(), |machine| machine.name))
    }

    async fn drop_row(&self, server_id: &str, machine_id: &str, kinds: &[CopyKind]) -> Result<()> {
        for kind in kinds {
            self.homes.drop_copy(server_id, machine_id, *kind).await?;
        }
        Ok(())
    }

    fn app(&self) -> Result<&AppHandle> {
        self.app.get().ok_or_else(|| Error::internal("the moves are not started yet"))
    }

    fn machines(&self) -> Result<&MachineService> {
        Ok(&self.app()?.state::<Machines>().service)
    }

    fn servers(&self) -> Result<&ServerService> {
        Ok(&self.app()?.state::<Servers>().service)
    }

    fn me(&self) -> Result<Arc<MoveService>> {
        self.me.upgrade().ok_or_else(|| Error::internal("the moves are shutting down"))
    }
}

#[async_trait]
impl HomeBook for MoveService {
    async fn epoch(&self, server_id: &str) -> Result<u64> {
        Ok(self.homes.get(server_id).await?.epoch)
    }
}

fn message(body: control_message::Body) -> demand_protocol::v1::ControlMessage {
    demand_protocol::v1::ControlMessage { body: Some(body) }
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
