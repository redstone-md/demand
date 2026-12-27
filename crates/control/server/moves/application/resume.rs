//! Going on without the machine a server lived on, and what becomes of its files there once it is back.

use std::time::Duration;

use demand_protocol::FILES_BUSY;
use demand_protocol::v1::{AdoptCopy, RetireServer, copy_command};
use voltrs::{Error, Result, StatusCode, log};

use super::{MoveService, lock};
use crate::bridges::Bridges;
use crate::domains::Domains;
use crate::machines::domain::RunPhase;
use crate::moves::domain::{CopyKind, ServerCopy, newest};
use crate::servers::domain::Server;
use crate::storage::Storage;
use crate::storage::application::BackupServer;

/// How long a machine has to be away before its servers may go back in time: an agent or the panel that
/// restarts is back sooner, with its servers still running.
pub(super) const GONE_AFTER: Duration = Duration::from_secs(60);
/// How long a machine may still be busy with a copy that lost its other side.
const BUSY_TRIES: u32 = 20;

/// The copy a server could go on from while its machine is gone.
pub struct Offer {
    /// The machine that is offline.
    pub gone: String,
    /// The machine the copy is on; `None` for the latest backup, which any machine can restore.
    pub copy: Option<ServerCopy>,
    /// Nothing changed after the copy was made, or its owner lets it go on from an older one.
    pub freely: bool,
}

impl MoveService {
    /// What the server could go on from now; `None` while its machine is there, or without any copy.
    pub async fn offer(&self, server: &Server) -> Result<Option<Offer>> {
        let machines = self.machines()?;
        let Some(gone) = server.machine_id.as_deref() else { return Ok(None) };
        if machines.live().outbound(gone).is_some() || machines.is_cloud(gone).await? {
            return Ok(None);
        }
        let Some(machine) = machines.get(gone).await? else { return Ok(None) };
        let home = self.homes.get(&server.id).await?;
        let mut copies = self.homes.copies(&server.id).await?;
        copies.retain(|copy| machines.copies(&copy.machine_id));
        for copy in std::mem::take(&mut copies) {
            // An egg can lose its ARM image after the copy was made.
            let facts = machines.get(&copy.machine_id).await?.map(|machine| machine.facts);
            if let Some(facts) = facts
                && self.servers()?.fits(server, &facts).await?
            {
                copies.push(copy);
            }
        }
        let gone = machine.name;
        if let Some(copy) = newest(copies) {
            let complete = copy.complete(&home);
            if !complete && !self.is_gone(&machine.id) {
                return Ok(None);
            }
            let freely = home.resume_alone || complete;
            return Ok(Some(Offer { gone, copy: Some(copy), freely }));
        }
        let Some(storage) = &self.app()?.state::<Storage>().service else { return Ok(None) };
        // Only an automatic server restores its backup elsewhere by itself.
        if !server.auto_placed || !storage.has_target(&server.id).await? {
            return Ok(None);
        }
        let saved = storage.is_saved(&server.id).await?;
        if !saved && !self.is_gone(&machine.id) {
            return Ok(None);
        }
        let freely = home.resume_alone || saved;
        Ok(Some(Offer { gone, copy: None, freely }))
    }

    /// Whether an offline machine is away for longer than a restart takes.
    pub fn is_gone(&self, machine_id: &str) -> bool {
        let left = lock(&self.left_at).get(machine_id).copied().unwrap_or(self.since);
        left.elapsed() >= GONE_AFTER
    }

    /// Whether the server's machine is gone and only its owner can let it go on, from an older copy.
    pub async fn waits_for_owner(&self, server: &Server) -> Result<bool> {
        Ok(self.offer(server).await?.is_some_and(|offer| !offer.freely))
    }

    /// Lets the server's next start restore a backup older than its last changes.
    pub fn permit(&self, server_id: &str) {
        lock(&self.permits).insert(server_id.to_owned());
    }

    /// Whether a start may restore the latest backup although something changed after it. Asking uses it up.
    pub async fn may_restore_older(&self, server_id: &str) -> Result<bool> {
        let permitted = lock(&self.permits).remove(server_id);
        Ok(permitted || self.homes.get(server_id).await?.resume_alone)
    }

    /// The server lives where its copy is from now on. The files on the machine that is gone are set aside when
    /// it returns.
    pub async fn go_on(&self, server: &Server, copy: &ServerCopy) -> Result<Server> {
        let (id, onto) = (server.id.as_str(), copy.machine_id.as_str());
        let gone = server.machine_id.as_deref().ok_or_else(Error::not_found)?;
        self.call_off(id).await;
        let epoch = self.homes.next_epoch(id).await?;
        self.patiently(onto, id, || copy_command::Op::Adopt(AdoptCopy { epoch, aside: false })).await?;
        self.aside(id, gone, 0).await?;
        self.homes.set_resumed(id, copy.taken_at).await?;
        self.homes.set_origin(id, None).await?;
        let server = self.servers()?.return_home(id, onto).await?;
        self.drop_row(id, onto, &[CopyKind::Spare, CopyKind::Leaving]).await?;
        log::info(&format!("server {id} goes on from its copy on machine {onto}"));
        self.announce(&server, gone).await;
        Ok(server)
    }

    /// The server restored its backup elsewhere while machine `from` was gone.
    pub(super) async fn left_gone(&self, server_id: &str, from: &str) -> Result<()> {
        let server = self.servers()?.find(server_id).await?.ok_or_else(Error::not_found)?;
        let made = match &self.app()?.state::<Storage>().service {
            Some(storage) => storage.snapshots(&BackupServer::of(&server), false).await.ok().flatten(),
            None => None,
        };
        let made = made.and_then(|list| list.first().map(|snapshot| snapshot.time.saturating_mul(1000)));
        // Without the time of the backup the owner is asked rather than anything deleted.
        self.homes.set_resumed(server_id, made.unwrap_or(0)).await?;
        self.aside(server_id, from, 0).await
    }

    /// The server's files its machines set aside, as far as they reported them.
    pub async fn asides(&self, server_id: &str) -> Result<Vec<ServerCopy>> {
        let mut copies = self.homes.copies(server_id).await?;
        copies.retain(|copy| copy.kind == CopyKind::Aside && copy.taken_at > 0);
        Ok(copies)
    }

    /// The newest copy to go on from, wherever it is.
    pub async fn latest(&self, server_id: &str) -> Result<Option<ServerCopy>> {
        Ok(newest(self.homes.copies(server_id).await?))
    }

    /// Goes back to the files set aside on machine `machine_id`; what the server has now is set aside instead.
    pub async fn use_aside(&self, server: &Server, machine_id: &str) -> Result<()> {
        let id = server.id.as_str();
        self.asides(id).await?.iter().find(|copy| copy.machine_id == machine_id).ok_or_else(Error::not_found)?;
        let machines = self.machines()?;
        if !machines.copies(machine_id) {
            return Err(Error::bad_request(crate::machines::application::OFFLINE));
        }
        let now = server.machine_id.as_deref().filter(|now| *now != machine_id);
        let run = now.and_then(|now| machines.live().server_run(now, id).flatten());
        if run.is_some_and(|run| !matches!(run.phase, RunPhase::Offline | RunPhase::Failed)) {
            return Err(Error::conflict("Stop the server first."));
        }
        let claim = self.servers()?.claim_wake(id);
        let _claim = claim.ok_or_else(|| Error::conflict("This server is already being started."))?;
        self.call_off(id).await;
        let changed_at = self.homes.get(id).await?.changed_at;
        let epoch = self.homes.next_epoch(id).await?;
        self.patiently(machine_id, id, || copy_command::Op::Adopt(AdoptCopy { epoch, aside: true })).await?;
        // Whatever is put away from here on is only deleted by the owner.
        self.homes.set_resumed(id, 0).await?;
        if let Some(now) = now {
            self.aside(id, now, changed_at.max(1)).await?;
        }
        self.homes.set_origin(id, None).await?;
        let server = self.servers()?.return_home(id, machine_id).await?;
        self.drop_row(id, machine_id, &[CopyKind::Aside]).await?;
        if let Some(now) = now {
            // One that is offline hears it when it is back.
            if machines.copies(now) {
                self.step(now, id, copy_command::Op::Retire(RetireServer { epoch, aside: true })).await?;
            }
            self.announce(&server, now).await;
        }
        Ok(())
    }

    /// Deletes the files set aside on machine `machine_id`.
    pub async fn delete_aside(&self, server_id: &str, machine_id: &str) -> Result<()> {
        let asides = self.asides(server_id).await?;
        let copy = asides.iter().find(|copy| copy.machine_id == machine_id).ok_or_else(Error::not_found)?;
        if !self.machines()?.copies(machine_id) {
            return Err(Error::bad_request(crate::machines::application::OFFLINE));
        }
        self.discard(copy).await
    }

    async fn aside(&self, server_id: &str, machine_id: &str, taken_at: i64) -> Result<()> {
        self.drop_row(server_id, machine_id, &[CopyKind::Spare, CopyKind::Leaving]).await?;
        self.homes
            .keep(&ServerCopy {
                server_id: server_id.to_owned(),
                machine_id: machine_id.to_owned(),
                kind: CopyKind::Aside,
                taken_at,
                bytes: 0,
                at_rest: false,
            })
            .await
    }

    /// As `step`, waiting while the machine still lets go of a copy that was called off.
    pub(super) async fn patiently(
        &self,
        machine_id: &str,
        server_id: &str,
        op: impl Fn() -> copy_command::Op,
    ) -> Result<()> {
        for _ in 1..BUSY_TRIES {
            match self.step(machine_id, server_id, op()).await {
                Err(error) if error.message().contains(FILES_BUSY) => {
                    tokio::time::sleep(Duration::from_secs(1)).await;
                }
                other => return other,
            }
        }
        self.step(machine_id, server_id, op()).await
    }

    /// Tells bridges and names where players find the server now.
    async fn announce(&self, server: &Server, previous: &str) {
        let Ok(app) = self.app() else { return };
        let bridges = &app.state::<Bridges>().service;
        bridges.follow_server(server, Some(previous)).await;
        if let Err(error) = bridges.server_changed(&server.id, Some(previous)).await {
            log::error(&format!("server {}: bridges not told of its machine: {}", server.id, error.message()));
        }
        let Ok(names) = app.state::<Domains>().service().cloned() else { return };
        let id = server.id.clone();
        tokio::spawn(async move {
            if let Err(error) = names.refresh(&id).await {
                log::warn(&format!("server {id}: DNS records not updated: {}", error.message()));
            }
        });
    }

    /// Why the server does not start by itself while its machine is gone.
    pub fn ask_first(gone: &str) -> Error {
        Error::new(
            StatusCode::CONFLICT,
            format!(
                "{gone} is off, and the server changed after its last copy. Open the server to start from that copy."
            ),
        )
    }
}
