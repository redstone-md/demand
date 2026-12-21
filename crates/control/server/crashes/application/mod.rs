//! Keeping the last crashes of each server, as the agents report them.

use std::sync::{Arc, OnceLock, Weak};

use demand_protocol::v1::{CrashStage as Stage, ServerCrash};
use voltrs::{AppHandle, Result, log};

use crate::crashes::domain::{Crash, CrashRepository, CrashStage};
use crate::machines::application::CrashObserver;
use crate::servers::Servers;

/// Crashes kept per server.
const KEEP: u64 = 5;
/// An agent sends no more; the limits stop a misbehaving one from filling the database.
const MAX_LINES: usize = 40;
const MAX_LINE: usize = 1000;

pub struct CrashService {
    crashes: Arc<dyn CrashRepository>,
    app: OnceLock<AppHandle>,
    me: Weak<CrashService>,
}

impl CrashService {
    pub fn new(crashes: Arc<dyn CrashRepository>) -> Arc<Self> {
        Arc::new_cyclic(|me| Self { crashes, app: OnceLock::new(), me: me.clone() })
    }

    pub fn attach(&self, app: AppHandle) {
        let _ = self.app.set(app);
    }

    /// The server's last crashes, newest first.
    pub async fn list(&self, server_id: &str) -> Result<Vec<Crash>> {
        self.crashes.list(server_id).await
    }

    /// Drops the crashes of a deleted server.
    pub async fn forget(&self, server_id: &str) -> Result<()> {
        self.crashes.forget(server_id).await
    }

    async fn record(&self, machine_id: &str, crash: Crash) -> Result<()> {
        let Some(app) = self.app.get() else { return Ok(()) };
        // An agent reports only on the servers placed on its machine.
        let server = app.state::<Servers>().service.find(&crash.server_id).await?;
        if server.is_none_or(|server| server.machine_id.as_deref() != Some(machine_id)) {
            return Ok(());
        }
        self.crashes.record(&crash, KEEP).await
    }
}

impl CrashObserver for CrashService {
    fn crashed(&self, machine_id: &str, crash: ServerCrash) {
        let (Some(me), Some(crash)) = (self.me.upgrade(), received(crash)) else { return };
        let machine_id = machine_id.to_owned();
        tokio::spawn(async move {
            if let Err(error) = me.record(&machine_id, crash).await {
                log::error(&format!("crash of a server on {machine_id} not saved: {}", error.message()));
            }
        });
    }
}

/// `None` for a stage this version does not know.
fn received(crash: ServerCrash) -> Option<Crash> {
    let stage = match crash.stage() {
        Stage::Install => CrashStage::Install,
        Stage::Start => CrashStage::Start,
        Stage::Run => CrashStage::Run,
        Stage::Unspecified => return None,
    };
    let cut = |text: String| text.chars().take(MAX_LINE).collect::<String>();
    let skipped = crash.lines.len().saturating_sub(MAX_LINES);
    Some(Crash {
        server_id: crash.server_id,
        at_ms: crash.at_ms,
        stage,
        exit_code: crash.exit_code,
        oom_killed: crash.oom_killed,
        uptime_seconds: crash.uptime_seconds,
        lines: crash.lines.into_iter().skip(skipped).map(cut).collect(),
        error: cut(crash.error),
    })
}
