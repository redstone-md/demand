//! A move from one machine to another: the data is copied and checked, the new machine takes it as the server's
//! own, and the old one keeps what it had as a spare once the server runs. Until then the old machine can start
//! the server again as if nothing had happened.

use std::time::Duration;

use demand_protocol::v1::{AdoptCopy, LiveCopy, RemoveServer, RetireServer, control_message, copy_command};
use voltrs::{Error, Result, log};

use super::{MoveService, Progress, lock, message};
use crate::app::now_ms;
use crate::bridges::Bridges;
use crate::machines::domain::RunPhase;
use crate::moves::domain::{CopyKind, ServerCopy, surplus};
use crate::servers::domain::Server;

/// Copies kept beside the live data: the last two homes, so a server that goes round between machines finds
/// most of its files there.
const KEPT_SPARES: usize = 2;
const STOP_LIMIT: Duration = Duration::from_secs(5 * 60);
/// The multiplayer list shows a move in steps of this many percent.
const SHOWN_STEP: u32 = 5;
const POLL: Duration = Duration::from_millis(500);

impl MoveService {
    /// Marks the server's data as still on machine `from` while its settings name the new one, so a move cut
    /// short by a restart is taken up again and never starts an empty world.
    pub async fn begin(&self, server_id: &str, from: &str) -> Result<()> {
        self.homes.set_origin(server_id, Some(from)).await
    }

    /// The server with its data where that really is, when its move to a machine will not go on: on the machine it
    /// was leaving, or only in its backup.
    pub async fn turn_back(&self, server: &Server) -> Result<Server> {
        let Some(machine_id) = server.machine_id.as_deref().filter(|_| server.restore_pending) else {
            return Ok(server.clone());
        };
        let servers = self.servers()?;
        // First the server: without its origin a restart now would lose sight of the data.
        let Some(origin) = self.homes.get(&server.id).await?.origin else {
            servers.unassign(&server.id, machine_id).await?;
            return servers.find(&server.id).await?.ok_or_else(Error::not_found);
        };
        let back = servers.return_home(&server.id, &origin).await?;
        self.homes.set_origin(&server.id, None).await?;
        Ok(back)
    }

    /// Refuses a move while the machine that holds the data cannot send it.
    pub async fn ready_to_leave(&self, from: &str) -> Result<()> {
        if self.can_carry(from, None) {
            return Ok(());
        }
        let name = self.machine_name(from).await?;
        Err(Error::bad_request(match self.machines()?.live().outbound(from) {
            None => format!("{name} is offline and holds this server's files. Connect it again to move them."),
            Some(_) => format!("Update the agent of {name}: it holds this server's files and is too old to send them."),
        }))
    }

    /// Brings the server's data from `from` to `to`, where the server can start afterwards.
    pub async fn carry(&self, server: &Server, from: &str, to: &str) -> Result<()> {
        let id = server.id.as_str();
        lock(&self.moving).insert(id.to_owned(), Progress::default());
        let carried = self.carry_over(server, from, to).await;
        lock(&self.moving).remove(id);
        carried
    }

    /// Notes how far a move is, and tells the bridge each time that shows.
    fn advanced(&self, server_id: &str, now: Progress) {
        let mut moving = lock(&self.moving);
        let Some(progress) = moving.get_mut(server_id) else { return };
        let step = |progress: Progress| progress.percent().map(|percent| percent / SHOWN_STEP);
        let shows = step(now) != step(*progress);
        *progress = now;
        drop(moving);
        let Ok(app) = self.app().cloned() else { return };
        if shows {
            let server_id = server_id.to_owned();
            tokio::spawn(async move {
                if let Err(error) = app.state::<Bridges>().service.moving(&server_id).await {
                    log::warn(&format!("server {server_id}: bridge not told of its move: {}", error.message()));
                }
            });
        }
    }

    async fn carry_over(&self, server: &Server, from: &str, to: &str) -> Result<()> {
        let id = server.id.as_str();
        self.rest(server, from).await?;
        self.call_off(id).await;
        // What an earlier try left there as live data is only a copy; it is told so before it is replaced.
        let epoch = self.homes.get(id).await?.epoch;
        self.patiently(to, id, || copy_command::Op::Retire(RetireServer { epoch, aside: false })).await?;
        let taken_at = now_ms();
        let report = |done, total| self.advanced(id, Progress { done, total });
        let copied = self.copy(id, (from, to), LiveCopy::Unspecified, &report).await?;
        log::info(&format!("server {id}: {} files copied, {} bytes sent", copied.files, copied.sent_bytes));
        let epoch = self.homes.next_epoch(id).await?;
        self.step(to, id, copy_command::Op::Adopt(AdoptCopy { epoch, aside: false })).await?;
        self.homes
            .keep(&ServerCopy {
                server_id: id.to_owned(),
                machine_id: from.to_owned(),
                kind: CopyKind::Leaving,
                taken_at,
                bytes: copied.bytes,
                at_rest: true,
            })
            .await?;
        self.drop_row(id, to, &[CopyKind::Spare, CopyKind::Leaving]).await?;
        // In this order: an origin left behind says nothing about a server that waits for no data.
        self.servers()?.restored(id).await?;
        self.homes.set_origin(id, None).await
    }

    /// The server runs at its new home: what machine `from` still has becomes a spare copy.
    pub async fn left(&self, server_id: &str, from: &str) -> Result<()> {
        let copies = self.homes.copies(server_id).await?;
        let leaving = copies.into_iter().find(|copy| copy.kind == CopyKind::Leaving && copy.machine_id == from);
        if let Some(copy) = leaving {
            self.homes.keep(&ServerCopy { kind: CopyKind::Spare, ..copy }).await?;
        }
        self.tell(from).await?;
        self.prune(server_id).await
    }

    /// The server went on from its backup, which holds all machine `from` has: that is a spare now, or deleted by
    /// an agent that keeps none.
    pub async fn left_saved(&self, server_id: &str, from: &str) -> Result<()> {
        self.homes.next_epoch(server_id).await?;
        let machines = self.machines()?;
        if machines.live().outbound(from).is_none() {
            return self.left_gone(server_id, from).await;
        }
        if !machines.copies(from) {
            let remove = control_message::Body::RemoveServer(RemoveServer { id: server_id.to_owned() });
            return machines.send(from, message(remove)).await;
        }
        let copy = ServerCopy {
            server_id: server_id.to_owned(),
            machine_id: from.to_owned(),
            kind: CopyKind::Spare,
            taken_at: now_ms(),
            bytes: 0,
            at_rest: true,
        };
        self.homes.keep(&copy).await?;
        self.tell(from).await?;
        self.prune(server_id).await
    }

    /// The move did not work out: the server lives on `home` again, whose files were never touched, and what
    /// `tried` has only saves sending it again.
    pub async fn returned(&self, server_id: &str, home: &str, tried: &str) -> Result<()> {
        self.homes.next_epoch(server_id).await?;
        self.homes.set_origin(server_id, None).await?;
        self.drop_row(server_id, home, &[CopyKind::Leaving, CopyKind::Spare]).await?;
        let base = ServerCopy {
            server_id: server_id.to_owned(),
            machine_id: tried.to_owned(),
            kind: CopyKind::Spare,
            taken_at: 0,
            bytes: 0,
            at_rest: false,
        };
        self.homes.keep(&base).await?;
        self.tell(tried).await?;
        self.tell(home).await
    }

    /// Stops the server on machine `from` if it still runs there.
    async fn rest(&self, server: &Server, from: &str) -> Result<()> {
        let machines = self.machines()?;
        let up = || {
            let run = machines.live().server_run(from, &server.id).flatten();
            run.is_some_and(|run| !matches!(run.phase, RunPhase::Offline | RunPhase::Failed))
        };
        if !up() {
            return Ok(());
        }
        let there = Server { machine_id: Some(from.to_owned()), ..server.clone() };
        self.app()?.state::<Bridges>().service.call_back(&there).await;
        self.servers()?.stop(&there, false, machines).await?;
        let stopped = tokio::time::timeout(STOP_LIMIT, async {
            while up() {
                tokio::time::sleep(POLL).await;
            }
        });
        stopped.await.map_err(|_| Error::bad_request("The server did not stop in time, so it was not moved."))
    }

    /// Deletes copies past the ones worth keeping. One on a machine that is offline goes the next time.
    pub(super) async fn prune(&self, server_id: &str) -> Result<()> {
        for copy in surplus(self.homes.copies(server_id).await?, KEPT_SPARES) {
            self.discard(&copy).await?;
        }
        Ok(())
    }

    /// Deletes one copy, if its machine can be reached.
    pub(super) async fn discard(&self, copy: &ServerCopy) -> Result<()> {
        if !self.machines()?.copies(&copy.machine_id) {
            return Ok(());
        }
        let drop = demand_protocol::v1::DropCopy { aside: copy.kind == CopyKind::Aside };
        self.step(&copy.machine_id, &copy.server_id, copy_command::Op::Drop(drop)).await?;
        self.homes.drop_copy(&copy.server_id, &copy.machine_id, copy.kind).await
    }

    /// Asks a machine for one step and waits until it is done.
    pub(super) async fn step(&self, machine_id: &str, server_id: &str, op: copy_command::Op) -> Result<()> {
        self.machines()?.copy_step(machine_id, server_id, op).await?.done().await.map(|_| ())
    }
}
