//! Crash reports: what a server's end looked like, for control to explain it. The last report of each server
//! is kept and sent again with every new session, since a crash can happen while the agent is disconnected.

use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

use demand_protocol::v1::{CrashStage, ServerCrash, ServerPhase, agent_message};

use super::console::last_line;
use super::docker::{Ending, Exit};
use super::output::clean;
use super::{Supervisor, lock};

/// Console lines a report carries.
const LINES: usize = 40;
/// Of one line; a daemon's answer can quote a whole build log.
const ERROR_CHARS: usize = 1000;

pub type Crashes = HashMap<String, ServerCrash>;

/// The egg's installer ended with an error; carries its output for the report.
#[derive(Debug)]
pub struct InstallFailed {
    exit: Exit,
    lines: Vec<String>,
    last: String,
}

impl InstallFailed {
    pub fn new(exit: Exit, output: &str) -> Self {
        let lines = output.lines().map(|line| cut(&clean(line))).collect();
        Self { exit, lines: tail(lines), last: last_line(output) }
    }
}

fn cut(line: &str) -> String {
    line.chars().take(ERROR_CHARS).collect()
}

impl std::fmt::Display for InstallFailed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "the installer exited with code {}: {}", self.exit.code, self.last)
    }
}

impl std::error::Error for InstallFailed {}

impl Supervisor {
    /// Every server's last crash, for a new session.
    pub fn crashes(&self) -> Vec<ServerCrash> {
        lock(&self.inner.crashes).values().cloned().collect()
    }

    /// Reports a process that ended on its own; called before its status changes, which tells the stage.
    pub(super) fn ended(&self, id: &str, exit: &Exit, ending: &Ending) {
        self.crashed(ServerCrash {
            server_id: id.to_owned(),
            stage: self.stage(id).into(),
            exit_code: Some(exit.code),
            oom_killed: ending.oom_killed,
            uptime_seconds: ending.uptime_seconds,
            lines: lock(&self.inner.output).last(id, LINES).iter().map(|line| cut(line)).collect(),
            ..ServerCrash::default()
        });
    }

    /// Reports a server that could not be installed or started; called before its status changes. A start
    /// refused before it began, such as during a backup, is no crash.
    pub(super) fn start_failed(&self, id: &str, error: &anyhow::Error) {
        let stage = self.stage(id);
        if stage == CrashStage::Unspecified {
            return;
        }
        let installer = error.downcast_ref::<InstallFailed>();
        self.crashed(ServerCrash {
            server_id: id.to_owned(),
            stage: stage.into(),
            exit_code: installer.map(|failed| failed.exit.code),
            lines: installer.map(|failed| failed.lines.clone()).unwrap_or_default(),
            error: match installer {
                Some(_) => String::new(),
                None => format!("{error:#}").chars().take(ERROR_CHARS).collect(),
            },
            ..ServerCrash::default()
        });
    }

    fn stage(&self, id: &str) -> CrashStage {
        match self.phase(id) {
            Some(ServerPhase::Installing) => CrashStage::Install,
            Some(ServerPhase::Starting) => CrashStage::Start,
            Some(ServerPhase::Online) => CrashStage::Run,
            _ => CrashStage::Unspecified,
        }
    }

    fn crashed(&self, crash: ServerCrash) {
        let id = crash.server_id.clone();
        if lock(&self.inner.removed).contains(&id) {
            return;
        }
        let at_ms = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as i64;
        let crash = ServerCrash { at_ms, ..crash };
        lock(&self.inner.crashes).insert(id, crash.clone());
        let _ = self.inner.updates.send(agent_message::Body::ServerCrash(crash));
    }
}

fn tail(mut lines: Vec<String>) -> Vec<String> {
    lines.split_off(lines.len().saturating_sub(LINES))
}
