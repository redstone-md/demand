//! What setting an instance up means, without storage or HTTP.

mod code;

use async_trait::async_trait;
use voltrs::prelude::*;

pub use code::SetupCode;

/// The owner of machines and tokens made before the first account; that account takes them over.
pub const NOBODY: &str = "setup";

/// The pages of the wizard after the account, in order.
#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum SetupStep {
    #[default]
    Machine,
    Backups,
    Extras,
    Server,
    Done,
}

impl SetupStep {
    const ALL: [SetupStep; 5] = [Self::Machine, Self::Backups, Self::Extras, Self::Server, Self::Done];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Machine => "machine",
            Self::Backups => "backups",
            Self::Extras => "extras",
            Self::Server => "server",
            Self::Done => "done",
        }
    }

    pub fn parse(value: &str) -> Self {
        Self::ALL.into_iter().find(|step| step.as_str() == value).unwrap_or_default()
    }
}

/// How far the setup of this instance is.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SetupRecord {
    /// The code the first account needs; kept as text, so every start can print the same link. Gone once used.
    pub code: Option<SetupCode>,
    /// Who made the first account and sees the wizard; `None` on instances older than the wizard.
    pub founder_id: Option<String>,
    pub step: SetupStep,
    /// Unix seconds when the wizard was finished or left.
    pub finished_at: Option<i64>,
}

impl SetupRecord {
    /// Whether `user_id` still has the wizard in front of them.
    pub fn in_progress_for(&self, user_id: &str) -> bool {
        self.finished_at.is_none() && self.founder_id.as_deref() == Some(user_id)
    }
}

/// Something shown to a person once.
#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Mark {
    /// The cards an invited member starts with.
    Welcome,
    /// The "Getting started" tile was closed.
    Checklist,
}

impl Mark {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Welcome => "welcome",
            Self::Checklist => "checklist",
        }
    }
}

/// The one record of the instance.
#[async_trait]
pub trait SetupRepository: Send + Sync {
    async fn load(&self) -> Result<Option<SetupRecord>>;
    async fn save(&self, record: &SetupRecord) -> Result<()>;
}

/// What each person has been shown.
#[async_trait]
pub trait MarkRepository: Send + Sync {
    async fn has(&self, user_id: &str, mark: Mark) -> Result<bool>;
    /// Setting a mark twice changes nothing.
    async fn set(&self, user_id: &str, mark: Mark) -> Result<()>;
}
