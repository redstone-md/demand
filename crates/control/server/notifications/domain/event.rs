//! Everything a notification can be about. To add an event:
//!
//! 1. add it to [`What`], with its [`Rule`] in `What::rule` and its texts in `words.rs`;
//! 2. call `Notifier::tell` where it happens.
//!
//! Only an event that owners switch on and off by itself also needs an [`EventKind`], with its label under
//! `notifications.kinds` in both UI catalogues. The compilers point at whatever is missing.

use std::time::Duration;

use voltrs::prelude::*;

const MINUTE: u64 = 60;
const HOUR: u64 = 60 * MINUTE;
const DAY: u64 = 24 * HOUR;

/// One switch in a channel's settings.
#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum EventKind {
    ServerCrashed,
    BackupFailed,
    CloudMachineFailed,
    MachineOffline,
    DiskFull,
    Budget,
    PlayerJoined,
    ServerReady,
}

impl EventKind {
    /// In the order the settings show them.
    pub const ALL: [Self; 8] = [
        Self::ServerCrashed,
        Self::BackupFailed,
        Self::CloudMachineFailed,
        Self::MachineOffline,
        Self::DiskFull,
        Self::Budget,
        Self::PlayerJoined,
        Self::ServerReady,
    ];

    /// The name a channel's choices are stored under.
    pub fn code(self) -> &'static str {
        match self {
            Self::ServerCrashed => "serverCrashed",
            Self::BackupFailed => "backupFailed",
            Self::CloudMachineFailed => "cloudMachineFailed",
            Self::MachineOffline => "machineOffline",
            Self::DiskFull => "diskFull",
            Self::Budget => "budget",
            Self::PlayerJoined => "playerJoined",
            Self::ServerReady => "serverReady",
        }
    }

    /// Whether a channel gets it until its owner decides. Good news is off: it comes with every session.
    pub fn on_by_default(self) -> bool {
        !matches!(self, Self::PlayerJoined | Self::ServerReady)
    }
}

/// What the event happened to; its owner is told.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum About {
    /// A server by id.
    Server(String),
    /// An enrolled machine by id.
    Machine(String),
    /// A cloud account, or a cloud machine that may have no record; `id` tells it apart from others.
    Cloud { owner_id: String, id: String, name: String },
}

/// What happened, with the facts its text needs.
#[derive(Clone, Debug, PartialEq)]
pub enum What {
    /// It crashed; `restart` is the attempt and their number when Demand starts it again.
    Crashed {
        restart: Option<(usize, usize)>,
    },
    InstallFailed,
    /// It crashed again after the last automatic restart.
    GaveUp {
        attempts: usize,
    },
    /// It crashed, and other servers have the memory it needs.
    NoRoom,
    BackupFailed {
        reason: String,
    },
    /// A test restore found the latest backup broken.
    BackupBroken {
        reason: String,
    },
    CloudMachineFailed {
        reason: String,
    },
    MachineOffline {
        minutes: u64,
        servers: Vec<String>,
    },
    MachineBack,
    DiskNearlyFull {
        free_bytes: u64,
    },
    BudgetLow {
        left: f64,
        credits: f64,
    },
    BudgetSpent,
    PlayerJoined,
    ServerReady,
}

/// How an event is switched and how often it may be repeated.
pub struct Rule {
    pub kind: EventKind,
    /// Names the event in the record of what was sent.
    pub code: &'static str,
    /// The same event about the same thing is sent once in this time.
    pub quiet: Duration,
}

impl What {
    pub fn backup_failed(error: &Error) -> Self {
        Self::BackupFailed { reason: reason(error) }
    }

    pub fn cloud_machine_failed(error: &Error) -> Self {
        Self::CloudMachineFailed { reason: reason(error) }
    }

    pub fn rule(&self) -> Rule {
        let (kind, code, quiet) = match self {
            Self::Crashed { .. } => (EventKind::ServerCrashed, "crashed", 30 * MINUTE),
            Self::InstallFailed => (EventKind::ServerCrashed, "install", 30 * MINUTE),
            Self::GaveUp { .. } => (EventKind::ServerCrashed, "gave_up", 30 * MINUTE),
            Self::NoRoom => (EventKind::ServerCrashed, "no_room", 30 * MINUTE),
            Self::BackupFailed { .. } => (EventKind::BackupFailed, "backup", 6 * HOUR),
            // Checks are a week apart; one asked for by hand is looked at there.
            Self::BackupBroken { .. } => (EventKind::BackupFailed, "backup_broken", 6 * HOUR),
            Self::CloudMachineFailed { .. } => (EventKind::CloudMachineFailed, "cloud_machine", 30 * MINUTE),
            Self::MachineOffline { .. } => (EventKind::MachineOffline, "offline", 30 * MINUTE),
            // Sent only after an `offline`, which is limited already.
            Self::MachineBack => (EventKind::MachineOffline, "back", 0),
            Self::DiskNearlyFull { .. } => (EventKind::DiskFull, "disk", DAY),
            // Once for the credits as entered: their time is part of the id.
            Self::BudgetLow { .. } => (EventKind::Budget, "budget_low", 90 * DAY),
            Self::BudgetSpent => (EventKind::Budget, "budget_spent", 90 * DAY),
            Self::PlayerJoined => (EventKind::PlayerJoined, "joined", 5 * MINUTE),
            Self::ServerReady => (EventKind::ServerReady, "ready", 5 * MINUTE),
        };
        Rule { kind, code, quiet: Duration::from_secs(quiet) }
    }
}

/// What the owner may read of an error. The text of an internal one is for the log, not for another service.
fn reason(error: &Error) -> String {
    if error.status().is_server_error() {
        return "an internal error; see the log of the panel".to_owned();
    }
    error.message().to_owned()
}

/// Something an owner may want to know.
#[derive(Clone, Debug, PartialEq)]
pub struct Event {
    pub about: About,
    pub what: What,
}

impl Event {
    pub fn server(id: &str, what: What) -> Self {
        Self { about: About::Server(id.to_owned()), what }
    }

    pub fn machine(id: &str, what: What) -> Self {
        Self { about: About::Machine(id.to_owned()), what }
    }

    pub fn cloud(owner_id: &str, id: &str, name: &str, what: What) -> Self {
        Self { about: About::Cloud { owner_id: owner_id.into(), id: id.into(), name: name.into() }, what }
    }

    /// What the record of sent notifications calls this event.
    pub fn key(&self) -> String {
        let (of, id) = match &self.about {
            About::Server(id) => ("server", id),
            About::Machine(id) => ("machine", id),
            About::Cloud { id, .. } => ("cloud", id),
        };
        format!("{}:{of}:{id}", self.what.rule().code)
    }

    /// The page of the panel that shows it.
    pub fn page(&self) -> String {
        match (&self.about, &self.what) {
            (About::Server(id), What::BackupFailed { .. } | What::BackupBroken { .. }) => {
                format!("/servers/{id}/backups")
            }
            (About::Server(id), _) => format!("/servers/{id}"),
            (About::Machine(id), _) => format!("/machines/{id}"),
            (About::Cloud { .. }, _) => "/clouds".to_owned(),
        }
    }
}
