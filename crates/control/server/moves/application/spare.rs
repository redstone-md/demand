//! Spare copies: after each stop and every few minutes of play a server's files are copied to another own
//! machine, which sends only what changed. When its machine is gone, the server goes on from there.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use demand_protocol::v1::{LiveCopy, PlayerQuery};
use tokio::sync::{Notify, Semaphore};
use voltrs::{Result, log};

use super::{MoveService, lock};
use crate::app::now_ms;
use crate::games::Games;
use crate::machines::application::Hold;
use crate::moves::domain::{CopyKind, ServerCopy, due};
use crate::servers::application::probe;
use crate::servers::domain::Server;
use crate::storage::Storage;

/// Copies under way at once, so the connection of the panel stays free for players.
const AT_ONCE: usize = 2;
/// How long the machines may take to let go of a copy that was called off.
const LET_GO: Duration = Duration::from_secs(20);

pub(super) struct Spares {
    /// Copies under way, each with the bell that calls it off.
    running: Mutex<HashMap<String, Arc<Notify>>>,
    /// Servers someone played on since their last copy.
    played: Mutex<HashSet<String>>,
    turns: Semaphore,
}

impl Default for Spares {
    fn default() -> Self {
        Self { running: Mutex::default(), played: Mutex::default(), turns: Semaphore::new(AT_ONCE) }
    }
}

impl MoveService {
    /// Looks at every online server once, and copies those that are due.
    pub async fn tick(&self) {
        let Ok(machines) = self.machines() else { return };
        for seen in machines.live().online_servers() {
            // An unknown count may be someone.
            if seen.players.as_ref().is_none_or(|players| players.online > 0) {
                lock(&self.spares.played).insert(seen.server_id.clone());
            }
            if !lock(&self.spares.played).contains(&seen.server_id) {
                continue;
            }
            match self.is_due(&seen.server_id, &seen.machine_id).await {
                Ok(true) => self.spare_later(seen.server_id, seen.machine_id, true, None),
                Ok(false) => {}
                Err(error) => log::error(&format!("server {}: copy not planned: {}", seen.server_id, error.message())),
            }
        }
    }

    async fn is_due(&self, server_id: &str, machine_id: &str) -> Result<bool> {
        let server = self.servers()?.find(server_id).await?;
        if server.is_none_or(|server| server.machine_id.as_deref() != Some(machine_id)) {
            return Ok(false);
        }
        let home = self.homes.get(server_id).await?;
        Ok(due(&home, &self.homes.copies(server_id).await?, now_ms()))
    }

    /// Copies a server that just stopped, unless a backup does that.
    pub(super) fn spare_after_stop(&self, machine_id: &str, server_id: &str, hold: Hold) {
        self.spare_later(server_id.to_owned(), machine_id.to_owned(), false, Some(hold));
    }

    fn spare_later(&self, server_id: String, machine_id: String, playing: bool, hold: Option<Hold>) {
        let Ok(me) = self.me() else { return };
        let bell = Arc::new(Notify::new());
        {
            let mut running = lock(&self.spares.running);
            if running.contains_key(&server_id) {
                return;
            }
            running.insert(server_id.clone(), bell.clone());
        }
        tokio::spawn(async move {
            let made = tokio::select! {
                made = me.spare(&server_id, &machine_id, playing) => made,
                () = bell.notified() => Ok(()),
            };
            lock(&me.spares.running).remove(&server_id);
            drop(hold);
            if let Err(error) = made {
                log::warn(&format!("server {server_id}: no spare copy: {}", error.message()));
            }
        });
    }

    /// Calls off a copy under way: a start elsewhere needs the machines now.
    pub(super) async fn call_off(&self, server_id: &str) {
        let Some(bell) = lock(&self.spares.running).get(server_id).cloned() else { return };
        bell.notify_one();
        let ended = async {
            while lock(&self.spares.running).contains_key(server_id) {
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
        };
        let _ = tokio::time::timeout(LET_GO, ended).await;
    }

    async fn spare(&self, server_id: &str, machine_id: &str, playing: bool) -> Result<()> {
        let Ok(_turn) = self.spares.turns.acquire().await else { return Ok(()) };
        let Some(server) = self.servers()?.find(server_id).await? else { return Ok(()) };
        let home = self.homes.get(server_id).await?;
        let kept = server.machine_id.as_deref() == Some(machine_id) && self.machines()?.copies(machine_id);
        if !kept || home.copy_minutes == 0 || server.restore_pending || (!playing && self.backs_up(server_id).await?) {
            return Ok(());
        }
        let how = if playing { self.reading(&server).await? } else { LiveCopy::Files };
        for target in self.spare_machines(&server, machine_id).await? {
            let taken_at = now_ms();
            let mut copied = self.copy(server_id, (machine_id, &target), how, &|_, _| {}).await;
            if copied.is_err() && how == LiveCopy::Minecraft {
                // A proxy knows no saving, and a game that hangs does not answer: better these files than none.
                copied = self.copy(server_id, (machine_id, &target), LiveCopy::Files, &|_, _| {}).await;
            }
            let copied = match copied {
                Ok(copied) => copied,
                Err(error) => {
                    log::warn(&format!("server {server_id}: machine {target} took no copy: {}", error.message()));
                    continue;
                }
            };
            lock(&self.spares.played).remove(server_id);
            let at_rest = !playing && self.homes.get(server_id).await?.changed_at < taken_at;
            let (server_id, machine_id) = (server_id.to_owned(), target);
            let bytes = copied.bytes;
            let copy = ServerCopy { server_id, machine_id, kind: CopyKind::Spare, taken_at, bytes, at_rest };
            self.homes.keep(&copy).await?;
            log::info(&format!("server {}: spare copy, {} bytes sent", server.id, copied.sent_bytes));
            return self.prune(&server.id).await;
        }
        Ok(())
    }

    /// Own machines for a spare: the one with the newest first, which needs the least, then by free disk.
    async fn spare_machines(&self, server: &Server, home: &str) -> Result<Vec<String>> {
        let copies = self.homes.copies(&server.id).await?;
        let mut found = Vec::new();
        for state in self.machines()?.placeable(&server.owner_id).await? {
            let id = state.machine.id;
            let mine = || copies.iter().filter(|copy| copy.machine_id == id);
            let taken = mine().any(|copy| copy.kind != CopyKind::Spare);
            if id == home
                || taken
                || !self.machines()?.copies(&id)
                || !self.servers()?.fits(server, &state.machine.facts).await?
            {
                continue;
            }
            let free = state.live.and_then(|live| live.last).map_or(0, |beat| beat.disk_available_bytes);
            let newest = mine().map(|copy| copy.taken_at).max();
            found.push((newest, free, id));
        }
        found.sort_by(|a, b| b.cmp(a));
        Ok(found.into_iter().map(|(_, _, id)| id).collect())
    }

    /// Whether every stop is already backed up.
    async fn backs_up(&self, server_id: &str) -> Result<bool> {
        let Some(storage) = &self.app()?.state::<Storage>().service else { return Ok(false) };
        Ok(storage.policy(server_id).await?.is_some_and(|policy| policy.after_stop && policy.target_id.is_some()))
    }

    async fn reading(&self, server: &Server) -> Result<LiveCopy> {
        let egg = self.app()?.state::<Games>().catalog.egg(&server.egg_id).await?;
        let minecraft = egg.is_some_and(|egg| probe(&egg, server).query == PlayerQuery::MinecraftSlp);
        Ok(if minecraft { LiveCopy::Minecraft } else { LiveCopy::Files })
    }
}
