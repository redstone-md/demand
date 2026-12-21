//! What a server's page shows of its crashes.

use demand_protocol::v1::Feature;
use voltrs::prelude::*;

use crate::access::domain::Capability;
use crate::crashes::Crashes;
use crate::crashes::domain::{Cause, Crash, CrashStage, diagnose};
use crate::lifecycle::Lifecycle;
use crate::lifecycle::application::RestartView;
use crate::machines::Machines;
use crate::machines::domain::{RunPhase, ServerRun};
use crate::servers::domain::Server;

#[model]
pub struct CrashView {
    /// Unix milliseconds.
    pub at: i64,
    pub stage: CrashStage,
    pub cause: Cause,
    /// The Java version the server asked for.
    pub java: Option<u32>,
    pub exit_code: Option<i64>,
    pub uptime_seconds: u64,
    /// The line the reason was read from, or what the machine said; `None` without console access.
    pub evidence: Option<String>,
    /// The last console lines, for those who may read the console.
    pub lines: Vec<String>,
}

impl CrashView {
    /// `console` tells whether the viewer may read what the server printed.
    fn new(crash: Crash, console: bool) -> Self {
        let found = diagnose(&crash);
        let evidence = found.evidence.or_else(|| Some(crash.error).filter(|error| !error.is_empty()));
        Self {
            at: crash.at_ms,
            stage: crash.stage,
            cause: found.cause,
            java: found.java,
            exit_code: crash.exit_code,
            uptime_seconds: crash.uptime_seconds,
            evidence: evidence.filter(|_| console),
            lines: if console { crash.lines } else { Vec::new() },
        }
    }
}

/// The server's last crashes and what Demand does about them.
#[model]
pub struct CrashPanel {
    /// Newest first.
    pub crashes: Vec<CrashView>,
    /// The server is down because of the newest one, not of a start that was refused later.
    pub current: bool,
    /// Automatic restarts; `None` when they are off or none was needed lately.
    pub restart: Option<RestartView>,
    /// The machine's agent is too old to say why a server crashed.
    pub agent_outdated: bool,
}

impl CrashPanel {
    pub async fn of(ctx: &Ctx, server: &Server, run: Option<&ServerRun>, capabilities: &[Capability]) -> Result<Self> {
        let console = capabilities.contains(&Capability::ServerConsole);
        let crashes = ctx.state::<Crashes>().service.list(&server.id).await?;
        let machines = &ctx.state::<Machines>().service;
        let outdated = |machine: &str| machines.lacks(machine, Feature::CrashReports);
        let failed = run.filter(|run| run.phase == RunPhase::Failed);
        let current = failed.zip(crashes.first()).is_some_and(|(run, crash)| crash.explains(&run.detail));
        Ok(Self {
            current,
            crashes: crashes.into_iter().map(|crash| CrashView::new(crash, console)).collect(),
            restart: ctx.state::<Lifecycle>().restarts.view(&server.id).filter(|_| server.auto_restart),
            agent_outdated: server.machine_id.as_deref().is_some_and(outdated),
        })
    }
}
