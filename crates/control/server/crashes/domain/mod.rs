//! A server's crash as its agent reported it, and the reason read from it.

mod diagnose;

pub use diagnose::{Cause, diagnose};

use async_trait::async_trait;
use voltrs::prelude::*;

/// How far the server got.
#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum CrashStage {
    /// The egg's installer failed.
    Install,
    /// It ended, or could not be started, before it was ready for players.
    Start,
    /// It was online.
    Run,
}

impl CrashStage {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Install => "install",
            Self::Start => "start",
            Self::Run => "run",
        }
    }

    pub fn parse(value: &str) -> Self {
        match value {
            "install" => Self::Install,
            "start" => Self::Start,
            _ => Self::Run,
        }
    }
}

/// One crash. The reason is read from it when it is shown, so better rules also explain older crashes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Crash {
    pub server_id: String,
    /// Unix milliseconds by the machine's clock; with the server it identifies the crash.
    pub at_ms: i64,
    pub stage: CrashStage,
    /// `None` when no process ran.
    pub exit_code: Option<i64>,
    pub oom_killed: bool,
    pub uptime_seconds: u64,
    /// The last console lines, oldest first.
    pub lines: Vec<String>,
    /// What the agent itself said went wrong; empty when the process just ended.
    pub error: String,
}

impl Crash {
    /// Whether the failure the agent put as `detail` is this crash. A start it refused later, such as without
    /// Docker, fails the server too but is no crash. The words are the agent's own, see its `watch.rs`.
    pub fn explains(&self, detail: &str) -> bool {
        match self.exit_code {
            _ if self.oom_killed => detail.starts_with("killed for using too much memory"),
            Some(code) => detail.contains(&format!("exited with code {code}:")),
            None => detail.starts_with(&self.error),
        }
    }
}

#[async_trait]
pub trait CrashRepository: Send + Sync {
    /// Stores the crash unless it is known, and drops the server's older ones past the newest `keep`.
    async fn record(&self, crash: &Crash, keep: u64) -> Result<()>;
    /// The server's crashes, newest first.
    async fn list(&self, server_id: &str) -> Result<Vec<Crash>>;
    async fn forget(&self, server_id: &str) -> Result<()>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_start_refused_later_is_not_put_down_to_the_crash_before_it() {
        let crash = |exit_code, oom_killed, error: &str| Crash {
            server_id: "s".into(),
            at_ms: 0,
            stage: CrashStage::Run,
            exit_code,
            oom_killed,
            uptime_seconds: 3,
            lines: Vec::new(),
            error: error.into(),
        };
        let refused = "this machine has no container runtime yet";
        for (crash, detail) in [
            (crash(Some(1), false, ""), "exited with code 1: boom"),
            (crash(Some(3), false, ""), "the installer exited with code 3: no space"),
            (crash(Some(137), true, ""), "killed for using too much memory: "),
            (crash(None, false, "cannot pull the image"), "cannot pull the image"),
        ] {
            assert!(crash.explains(detail), "{detail}");
            assert!(!crash.explains(refused), "{detail}");
        }
    }
}
