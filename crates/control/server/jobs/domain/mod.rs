//! Work on a server that takes a while and must not be lost when Demand restarts.

mod left;

use async_trait::async_trait;
use uuid::Uuid;
use voltrs::Result;

pub use left::{Left, left_over};

use crate::app::now_ms;
use crate::room::application::Starter;

/// What was being done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JobKind {
    /// The server stops, or has crashed, and starts again.
    Restart,
    /// Other servers stop, and then this one starts.
    Swap,
    /// A machine is found for the server and its world is brought there.
    Wake,
    /// A player knocked; the server starts once its world is saved.
    Knock,
    /// Its world is backed up after a stop.
    Backup,
    /// An idle server is backed up, and its machine is given back.
    Release,
}

impl JobKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Restart => "restart",
            Self::Swap => "swap",
            Self::Wake => "wake",
            Self::Knock => "knock",
            Self::Backup => "backup",
            Self::Release => "release",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        [Self::Restart, Self::Swap, Self::Wake, Self::Knock, Self::Backup, Self::Release]
            .into_iter()
            .find(|kind| kind.as_str() == value)
    }

    /// Whether the server was to run at the end of it.
    pub fn starts(self) -> bool {
        !matches!(self, Self::Backup | Self::Release)
    }
}

/// One job in progress. Its record goes when it ends, however it ends.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Job {
    pub id: String,
    pub server_id: String,
    pub kind: JobKind,
    /// Who asked for it, as consoles name them.
    pub name: String,
    /// The account behind it; `None` for a player at a bridge or Demand itself.
    pub actor_id: Option<String>,
    /// Whether a start without an account may create a cloud machine.
    pub create_machine: bool,
    /// Which attempt a restart after a crash is, such as `1/3`; not empty for a backup of a crashed server.
    pub detail: Option<String>,
    /// Unix milliseconds.
    pub made_at: i64,
}

impl Job {
    /// A job that ends in a start `by` asked for.
    pub fn start(kind: JobKind, server_id: &str, by: &Starter) -> Self {
        Self {
            name: by.name.clone(),
            actor_id: by.actor.as_ref().map(|actor| actor.id().to_owned()),
            create_machine: by.create_machine,
            detail: by.restart.clone(),
            ..Self::new(kind, server_id)
        }
    }

    /// A knock that waits. A server has at most one, so the next one takes its record.
    pub fn knock(server_id: &str) -> Self {
        Self { id: Self::knock_id(server_id), ..Self::new(JobKind::Knock, server_id) }
    }

    pub fn knock_id(server_id: &str) -> String {
        format!("knock-{server_id}")
    }

    pub fn backup(server_id: &str, after_crash: bool) -> Self {
        Self { detail: after_crash.then(|| "crash".to_owned()), ..Self::new(JobKind::Backup, server_id) }
    }

    pub fn release(server_id: &str) -> Self {
        Self::new(JobKind::Release, server_id)
    }

    fn new(kind: JobKind, server_id: &str) -> Self {
        Self {
            id: Uuid::now_v7().to_string(),
            server_id: server_id.to_owned(),
            kind,
            name: String::new(),
            actor_id: None,
            create_machine: false,
            detail: None,
            made_at: now_ms(),
        }
    }
}

#[async_trait]
pub trait JobRepository: Send + Sync {
    /// Writes the record, in place of one with the same id.
    async fn put(&self, job: &Job) -> Result<()>;
    async fn delete(&self, id: &str) -> Result<()>;
    /// Deletes the server's records of these kinds.
    async fn delete_of(&self, server_id: &str, kinds: &[JobKind]) -> Result<()>;
    /// Every record, oldest first.
    async fn all(&self) -> Result<Vec<Job>>;
}
