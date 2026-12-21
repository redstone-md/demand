//! How much room a target has, and what Demand's repositories take in it.

use async_trait::async_trait;
use voltrs::Result;

/// Space of a storage as its API or disk reports it. Each part is `None` when the service does not say.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Space {
    pub total: Option<u64>,
    pub used: Option<u64>,
    pub free: Option<u64>,
}

impl Space {
    /// From a total and the part in use, as most drive APIs report it; an unlimited plan has no total.
    pub fn of(total: Option<u64>, used: Option<u64>) -> Self {
        let free = total.zip(used).map(|(total, used)| total.saturating_sub(used));
        Self { total, used, free }
    }

    /// Whether over nine tenths are in use, so the next backups may not fit.
    pub fn nearly_full(&self) -> bool {
        self.total.zip(self.used).is_some_and(|(total, used)| u128::from(used) * 10 > u128::from(total) * 9)
    }

    /// Whether `needed` bytes are known not to fit. An unknown free space or estimate never refuses.
    pub fn lacks(&self, needed: Option<u64>) -> bool {
        self.free.zip(needed).is_some_and(|(free, needed)| free < needed)
    }
}

/// The size of each server's repository in each target, as the agent reported it after the last job.
#[async_trait]
pub trait UsageRepository: Send + Sync {
    async fn record(&self, target_id: &str, server_id: &str, bytes: u64) -> Result<()>;
    /// The sum over the target's repositories that servers still back up to.
    async fn total(&self, target_id: &str) -> Result<u64>;
    /// The size of one server's repository; `None` when it was never reported.
    async fn of(&self, target_id: &str, server_id: &str) -> Result<Option<u64>>;
    /// Drops the server's readings, once it is deleted or backs up elsewhere: a repository nobody reports on
    /// again would otherwise hold its quota forever.
    async fn forget(&self, server_id: &str) -> Result<()>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_known_shortage_refuses_a_backup() {
        let full = Space::of(Some(100), Some(95));
        assert!(full.lacks(Some(10)));
        assert!(!full.lacks(Some(5)));
        assert!(!full.lacks(None));
        assert!(!Space::of(None, Some(95)).lacks(Some(10)));
        assert!(full.nearly_full() && !Space::of(Some(100), Some(90)).nearly_full());
        assert!(!Space::of(None, Some(95)).nearly_full());
    }
}
