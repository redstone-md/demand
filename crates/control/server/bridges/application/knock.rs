//! What becomes of a player's knock: the server starts now, or, while its world is being saved, right after.

use async_trait::async_trait;
use voltrs::Result;

use crate::bridges::domain::{PendingWakes, WakeLimiter};

/// Where a server is for a player who wants in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    /// It runs or is starting.
    Up,
    /// Nothing keeps it from starting.
    Down,
    /// It is stopping, or a backup, restore or release works on its world.
    Saving,
    /// A knock may not start it; the reason goes to the log.
    Refused(&'static str),
}

/// The server as the knock flow sees and starts it.
#[async_trait]
pub trait KnockSteps: Send + Sync {
    async fn standing(&self) -> Result<Standing>;
    async fn start(&self) -> Result<()>;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Started,
    /// It starts once its world is saved.
    Remembered,
    AlreadyUp,
    /// A bridge started it within the last minute: `settle` may start it in this many milliseconds.
    TooSoon(i64),
    Refused(&'static str),
}

#[derive(Default)]
pub struct Knocks {
    pending: PendingWakes,
    limiter: WakeLimiter,
}

impl Knocks {
    /// A player joined at `now`, in Unix milliseconds.
    pub async fn knock<S: KnockSteps>(&self, server_id: &str, now: i64, steps: &S) -> Result<Outcome> {
        match steps.standing().await? {
            Standing::Up => Ok(Outcome::AlreadyUp),
            Standing::Refused(why) => Ok(Outcome::Refused(why)),
            Standing::Saving => {
                self.pending.remember(server_id, now);
                // The job may have ended between the look and the note; nobody would come back for it then.
                let started = self.settle(server_id, now, steps).await?;
                Ok(if started { Outcome::Started } else { Outcome::Remembered })
            }
            Standing::Down => {
                // Counted only now, right before the start: a refused knock must not hold the next one back.
                if !self.limiter.allow(server_id, now) {
                    self.pending.remember(server_id, now);
                    return Ok(Outcome::TooSoon(self.limiter.wait(server_id, now)));
                }
                self.pending.forget(server_id);
                steps.start().await?;
                Ok(Outcome::Started)
            }
        }
    }

    /// Something the server waited for ended: starts it if a knock waits. True when it did.
    pub async fn settle<S: KnockSteps>(&self, server_id: &str, now: i64, steps: &S) -> Result<bool> {
        if !self.pending.waits(server_id, now) {
            return Ok(false);
        }
        match steps.standing().await? {
            Standing::Saving => Ok(false),
            Standing::Up | Standing::Refused(_) => {
                self.pending.forget(server_id);
                Ok(false)
            }
            Standing::Down => {
                if !self.pending.take(server_id, now) {
                    return Ok(false);
                }
                // Counts as this minute's start, though the limit does not hold back a promised one.
                self.limiter.allow(server_id, now);
                steps.start().await?;
                Ok(true)
            }
        }
    }

    pub fn waits(&self, server_id: &str, now: i64) -> bool {
        self.pending.waits(server_id, now)
    }

    /// The owner decided otherwise.
    pub fn forget(&self, server_id: &str) {
        self.pending.forget(server_id);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;

    const MINUTE: i64 = 60_000;

    struct Fake {
        standing: Mutex<Standing>,
        starts: AtomicUsize,
    }

    impl Fake {
        fn new(standing: Standing) -> Self {
            Self { standing: Mutex::new(standing), starts: AtomicUsize::new(0) }
        }

        fn becomes(&self, standing: Standing) {
            *self.standing.lock().unwrap() = standing;
        }

        fn starts(&self) -> usize {
            self.starts.load(Ordering::Relaxed)
        }
    }

    #[async_trait]
    impl KnockSteps for Fake {
        async fn standing(&self) -> Result<Standing> {
            Ok(*self.standing.lock().unwrap())
        }
        async fn start(&self) -> Result<()> {
            self.starts.fetch_add(1, Ordering::Relaxed);
            self.becomes(Standing::Up);
            Ok(())
        }
    }

    #[tokio::test]
    async fn a_join_during_a_backup_starts_the_server_once_when_it_ends() {
        let (knocks, server) = (Knocks::default(), Fake::new(Standing::Saving));
        assert_eq!(knocks.knock("a", 0, &server).await.unwrap(), Outcome::Remembered);
        assert!(knocks.waits("a", MINUTE));
        // The stop ended but its backup runs.
        assert!(!knocks.settle("a", MINUTE, &server).await.unwrap());
        assert_eq!(server.starts(), 0);

        server.becomes(Standing::Down);
        assert!(knocks.settle("a", 2 * MINUTE, &server).await.unwrap());
        server.becomes(Standing::Down);
        assert!(!knocks.settle("a", 3 * MINUTE, &server).await.unwrap(), "one knock starts it once");
        assert_eq!(server.starts(), 1);
    }

    #[tokio::test]
    async fn a_waiting_join_is_dropped_by_the_owner_or_after_a_quarter_of_an_hour() {
        let (knocks, server) = (Knocks::default(), Fake::new(Standing::Saving));
        knocks.knock("a", 0, &server).await.unwrap();
        knocks.forget("a");
        server.becomes(Standing::Down);
        assert!(!knocks.settle("a", MINUTE, &server).await.unwrap());

        server.becomes(Standing::Saving);
        knocks.knock("a", 0, &server).await.unwrap();
        server.becomes(Standing::Down);
        assert!(!knocks.settle("a", 16 * MINUTE, &server).await.unwrap());
        assert_eq!(server.starts(), 0);
    }

    #[tokio::test]
    async fn a_sleeping_server_starts_at_once_and_at_most_once_a_minute() {
        let (knocks, server) = (Knocks::default(), Fake::new(Standing::Down));
        assert_eq!(knocks.knock("a", 0, &server).await.unwrap(), Outcome::Started);
        assert_eq!(knocks.knock("a", 1, &server).await.unwrap(), Outcome::AlreadyUp);
        server.becomes(Standing::Down);
        assert_eq!(knocks.knock("a", 2, &server).await.unwrap(), Outcome::TooSoon(MINUTE - 2));
        assert_eq!(server.starts(), 1);
        // The player was told it starts, so it does, as soon as it may.
        assert!(knocks.settle("a", MINUTE, &server).await.unwrap());
    }
}
