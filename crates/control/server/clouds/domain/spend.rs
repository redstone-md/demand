//! What cloud machines cost: metered usage and the credits an owner has left.

use async_trait::async_trait;
use voltrs::Result;

/// What a usage record bills: the running machine, or its disk, which is billed asleep too.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UsageKind {
    Running,
    Disk,
}

impl UsageKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Running => "running",
            Self::Disk => "disk",
        }
    }

    pub fn parse(value: &str) -> Self {
        if value == "disk" { Self::Disk } else { Self::Running }
    }
}

/// A span during which a machine was billed at one estimated rate.
#[derive(Clone, Debug)]
pub struct Usage {
    pub id: String,
    pub owner_id: String,
    pub account_id: String,
    pub machine_id: String,
    pub kind: UsageKind,
    pub usd_per_hour: f64,
    pub started_at: i64,
    /// `None` while it is still billed.
    pub ended_at: Option<i64>,
}

impl Usage {
    /// The estimated cost of the part of this span between `from` and `to`, Unix seconds.
    pub fn cost(&self, from: i64, to: i64) -> f64 {
        let start = self.started_at.max(from);
        let end = self.ended_at.unwrap_or(to).min(to);
        if end <= start { 0.0 } else { self.usd_per_hour * (end - start) as f64 / 3600.0 }
    }
}

/// Credits an owner has on a cloud account, as they entered them; spending counts from `set_at`.
#[derive(Clone, Debug)]
pub struct Budget {
    pub account_id: String,
    pub owner_id: String,
    pub credits_usd: f64,
    /// When the credits expire, Unix seconds.
    pub expires_at: Option<i64>,
    pub set_at: i64,
}

#[async_trait]
pub trait UsageRepository: Send + Sync {
    async fn open(&self, usage: &Usage) -> Result<()>;
    /// Ends the open spans of the machine, of one kind or of every kind.
    async fn close(&self, machine_id: &str, kind: Option<UsageKind>, at: i64) -> Result<()>;
    /// The rate of the open span of `kind`; `None` when it is not billed now.
    async fn open_rate(&self, machine_id: &str, kind: UsageKind) -> Result<Option<f64>>;
    /// An owner's spans that were billed at some time after `since`.
    async fn since(&self, owner_id: &str, since: i64) -> Result<Vec<Usage>>;
}

#[async_trait]
pub trait BudgetRepository: Send + Sync {
    /// Sets or replaces the budget of the account.
    async fn put(&self, budget: &Budget) -> Result<()>;
    async fn list(&self, owner_id: &str) -> Result<Vec<Budget>>;
    async fn delete(&self, account_id: &str) -> Result<()>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_span_costs_only_the_hours_inside_the_window() {
        let usage = Usage {
            id: "u".into(),
            owner_id: "o".into(),
            account_id: "a".into(),
            machine_id: "m".into(),
            kind: UsageKind::Running,
            usd_per_hour: 0.02,
            started_at: 0,
            ended_at: Some(10 * 3600),
        };
        assert!((usage.cost(5 * 3600, 20 * 3600) - 0.10).abs() < 1e-9);
        assert_eq!(usage.cost(11 * 3600, 20 * 3600), 0.0);
        let open = Usage { ended_at: None, ..usage };
        assert!((open.cost(0, 2 * 3600) - 0.04).abs() < 1e-9);
    }
}
