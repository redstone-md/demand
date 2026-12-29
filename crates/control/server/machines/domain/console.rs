//! Lines of a server's console as the control plane keeps them: what the game printed, commands typed
//! into it, and events of the panel itself.

use voltrs::prelude::*;

use super::RunPhase;

/// Where a console line comes from.
#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum LineKind {
    /// The game's standard output or error.
    Output,
    /// A command someone sent from the panel.
    Command,
    /// Something the panel did or saw, such as a start or a crash.
    System,
}

/// What a `system` line reports; the browser words it in the reader's language.
#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ConsoleEvent {
    Start,
    /// A player's join started the server, through its bridge.
    Join,
    Stop,
    Kill,
    /// Demand stopped the server after it had no players for the minutes in the line's text.
    Idle,
    /// The server stopped to make room for another one, which the text names.
    Swap,
    Installing,
    Starting,
    Online,
    Stopping,
    Stopped,
    Failed,
    /// Someone other than the owner changed settings; the text names what.
    Settings,
    /// Someone other than the owner changed files; the text names the path.
    Files,
    /// Someone other than the owner started a backup.
    Backup,
    /// Someone other than the owner started a restore.
    Restore,
    /// A step of an on-demand wake; the text names it, such as "restoring the backup".
    Wake,
    /// A step of an on-demand release; the text names it, such as "backing up".
    Release,
    /// The cloud takes back the spot machine the server runs on, so Demand stops the server.
    Reclaimed,
    /// Demand starts the server again after a crash; the text is which attempt this is, as "1/3".
    Restart,
    /// Demand stopped restarting a server that keeps crashing; the text is how many attempts it made.
    GaveUp,
}

impl ConsoleEvent {
    /// The event of a server reaching `phase`; `None` for phases the agent does not report.
    pub fn of(phase: RunPhase) -> Option<Self> {
        Some(match phase {
            RunPhase::Installing => Self::Installing,
            RunPhase::Starting => Self::Starting,
            RunPhase::Online => Self::Online,
            RunPhase::Stopping => Self::Stopping,
            RunPhase::Offline => Self::Stopped,
            RunPhase::Failed => Self::Failed,
            RunPhase::Waking => return None,
        })
    }
}

/// One console line.
#[model]
#[derive(Clone, Debug, PartialEq)]
pub struct ConsoleLine {
    /// Unix milliseconds when the control plane received or wrote the line.
    pub at: i64,
    pub kind: LineKind,
    /// The printed text, the command, or a detail of the event, such as why a start failed.
    pub text: String,
    /// What a `system` line reports.
    pub event: Option<ConsoleEvent>,
    /// The user who sent a command or pressed a power button.
    pub actor: Option<String>,
}

impl ConsoleLine {
    pub fn is_output(&self) -> bool {
        self.kind == LineKind::Output
    }

    pub fn output(at: i64, text: String) -> Self {
        Self { at, kind: LineKind::Output, text, event: None, actor: None }
    }

    pub fn command(at: i64, text: String, actor: &str) -> Self {
        Self { at, kind: LineKind::Command, text, event: None, actor: Some(actor.to_owned()) }
    }

    pub fn system(at: i64, event: ConsoleEvent, text: String, actor: Option<&str>) -> Self {
        Self { at, kind: LineKind::System, text, event: Some(event), actor: actor.map(str::to_owned) }
    }
}
