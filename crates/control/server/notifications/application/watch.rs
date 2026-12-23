//! Machines as they come and go: one that stays away while servers ran on it, a disk that fills up, and
//! servers a player woke that are ready now. All of it follows from what agents report.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use voltrs::{Result, log};

use super::delivery::Outcome;
use super::{NotificationService, Notifier};
use crate::machines::application::{AgentObserver, LiveStatus};
use crate::machines::domain::RunPhase;
use crate::notifications::domain::{Event, What};

const GIB: u64 = 1024 * 1024 * 1024;
/// A disk is nearly full below a tenth of it, but never while this much is free.
const PLENTY: u64 = 10 * GIB;
/// How often a disk that stays full is looked at again; the event itself is sent once a day at most.
const DISK_EVERY: Duration = Duration::from_secs(60 * 60);
/// A wake takes less; an older one ended some other way.
const WAKE_LIMIT: Duration = Duration::from_secs(60 * 60);

#[derive(Default)]
pub struct Watch {
    /// The servers that run on each connected machine.
    running: Mutex<HashMap<String, HashSet<String>>>,
    /// Machines that went away with servers on them.
    away: Mutex<HashMap<String, Away>>,
    numbers: AtomicU64,
    /// When each machine with a full disk was last looked at.
    disks: Mutex<HashMap<String, Instant>>,
}

struct Away {
    number: u64,
    /// The owner knows.
    told: bool,
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Whether so little is free that a world may soon not fit.
fn nearly_full(free: u64, total: u64) -> bool {
    free < PLENTY && free < total / 10
}

impl NotificationService {
    /// A player's join started the server.
    pub fn player_woke(&self, server_id: &str) {
        lock(&self.woken).insert(server_id.to_owned(), Instant::now());
        self.tell(Event::server(server_id, What::PlayerJoined));
    }

    /// Tells the owner once the machine has been away for a while, unless it is back by then.
    async fn wait_away(&self, machine_id: &str, number: u64, servers: HashSet<String>) -> Result<()> {
        let left = Instant::now();
        let gone = || lock(&self.watch.away).get(machine_id).is_some_and(|away| away.number == number);
        let mut wait = self.timing.grace;
        loop {
            tokio::time::sleep(wait).await;
            // A cloud machine is Demand's to power; the clouds report what goes wrong there.
            if !gone() || self.world()?.is_cloud(machine_id).await? {
                return Ok(());
            }
            let mut names = Vec::new();
            for id in &servers {
                names.extend(self.world()?.server(id).await?.map(|server| server.name));
            }
            names.sort_unstable();
            let what = What::MachineOffline { minutes: left.elapsed().as_secs() / 60, servers: names };
            match self.deliver(&Event::machine(machine_id, what)).await? {
                // It was away a moment ago too. The owner thinks it is back, so they hear of it later if it is not.
                Outcome::Quiet(rest) => wait = rest,
                Outcome::Nobody => return Ok(()),
                Outcome::Sent => break,
            }
        }
        match lock(&self.watch.away).get_mut(machine_id).filter(|away| away.number == number) {
            Some(away) => away.told = true,
            // It came back while the message was on its way.
            None => self.tell(Event::machine(machine_id, What::MachineBack)),
        }
        Ok(())
    }
}

impl AgentObserver for NotificationService {
    fn session_ready(&self, machine_id: &str) {
        // The agent repeats the phases of its servers next.
        lock(&self.watch.running).remove(machine_id);
        if lock(&self.watch.away).remove(machine_id).is_some_and(|away| away.told) {
            self.tell(Event::machine(machine_id, What::MachineBack));
        }
    }

    fn session_ended(&self, machine_id: &str) {
        let servers = lock(&self.watch.running).remove(machine_id).unwrap_or_default();
        let (Some(me), false) = (self.me.upgrade(), servers.is_empty()) else { return };
        let number = self.watch.numbers.fetch_add(1, Ordering::Relaxed);
        lock(&self.watch.away).insert(machine_id.to_owned(), Away { number, told: false });
        let machine_id = machine_id.to_owned();
        tokio::spawn(async move {
            if let Err(error) = me.wait_away(&machine_id, number, servers).await {
                log::error(&format!("machine {machine_id} went away: {}", error.message()));
            }
        });
    }

    fn phase_changed(&self, machine_id: &str, server_id: &str) {
        let phase = self.world().ok().and_then(|world| world.phase(machine_id, server_id));
        let up = !matches!(phase, None | Some(RunPhase::Offline | RunPhase::Failed));
        {
            let mut running = lock(&self.watch.running);
            let servers = running.entry(machine_id.to_owned()).or_default();
            if up {
                servers.insert(server_id.to_owned());
            } else {
                servers.remove(server_id);
            }
        }
        if matches!(phase, Some(RunPhase::Online | RunPhase::Failed)) {
            let woken = lock(&self.woken).remove(server_id).is_some_and(|at| at.elapsed() < WAKE_LIMIT);
            if woken && phase == Some(RunPhase::Online) {
                self.tell(Event::server(server_id, What::ServerReady));
            }
        }
    }

    fn usage_reported(&self, machine_id: &str, status: &LiveStatus) {
        let (Some(beat), total) = (&status.last, status.disk_total()) else { return };
        let free = beat.disk_available_bytes;
        if !nearly_full(free, total) {
            return;
        }
        {
            let mut disks = lock(&self.watch.disks);
            if disks.get(machine_id).is_some_and(|at| at.elapsed() < DISK_EVERY) {
                return;
            }
            disks.insert(machine_id.to_owned(), Instant::now());
        }
        self.tell(Event::machine(machine_id, What::DiskNearlyFull { free_bytes: free }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_disk_is_nearly_full_by_share_and_by_what_is_left() {
        assert!(nearly_full(GIB, 20 * GIB));
        assert!(!nearly_full(3 * GIB, 20 * GIB));
        assert!(!nearly_full(100 * GIB, 4000 * GIB), "5 % of a large disk is a lot of room");
        assert!(!nearly_full(0, 0), "an agent that cannot tell reports zeros");
    }
}
