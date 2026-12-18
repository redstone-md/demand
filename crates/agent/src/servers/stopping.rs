//! Stopping servers and typing into their consoles.

use std::time::Duration;

use anyhow::{Context, Result};
use demand_protocol::v1::ServerPhase;

use super::console::signal_name;
use super::{NO_RUNTIME, Supervisor, lock};
use crate::session::log;

/// How long a server may take to stop after its stop command before it is killed.
const STOP_GRACE: Duration = Duration::from_secs(60);
/// Longer console input is refused: no game reads a line this long.
const MAX_INPUT: usize = 1000;

impl Supervisor {
    pub fn stop(&self, id: String, kill: bool) {
        let supervisor = self.clone();
        tokio::spawn(async move {
            if let Err(error) = supervisor.halt(&id, kill).await {
                log(&format!("server {id}: {error:#}"));
            }
        });
    }

    async fn halt(&self, id: &str, kill: bool) -> Result<()> {
        let runtime = self.inner.runtime.as_ref().context(NO_RUNTIME)?;
        let phase = self.phase(id);
        if !matches!(
            phase,
            Some(ServerPhase::Installing | ServerPhase::Starting | ServerPhase::Online | ServerPhase::Stopping)
        ) {
            return Ok(());
        }
        // The container may not exist yet: `run` sees the mark before it creates one.
        if matches!(phase, Some(ServerPhase::Installing | ServerPhase::Starting)) {
            lock(&self.inner.halted).insert(id.to_owned());
        }
        self.report(id, ServerPhase::Stopping, "");
        if phase == Some(ServerPhase::Installing) {
            return Ok(());
        }
        let stop = lock(&self.inner.stops).get(id).cloned().unwrap_or_else(|| "^SIGTERM".into());
        if kill {
            return runtime.signal(id, "SIGKILL").await;
        }
        match stop.strip_prefix('^') {
            Some(signal) => runtime.signal(id, &signal_name(signal)).await?,
            // Before the container is up there is no console; the grace period below still applies.
            None => {
                if let Err(error) = runtime.send(id, &stop).await {
                    log(&format!("server {id}: cannot send the stop command: {error:#}"));
                }
            }
        }
        tokio::time::sleep(STOP_GRACE).await;
        if self.phase(id) == Some(ServerPhase::Stopping) {
            log(&format!("server {id} did not stop within {}s; killing it", STOP_GRACE.as_secs()));
            runtime.signal(id, "SIGKILL").await?;
        }
        Ok(())
    }

    /// Writes `line` to a running server's console.
    pub fn input(&self, id: String, line: String) {
        if line.chars().count() > MAX_INPUT || line.contains(['\n', '\r']) {
            log(&format!("server {id}: refused console input of {} bytes", line.len()));
            return;
        }
        // While starting, the container may not exist yet; the control plane accepts commands only online.
        if self.phase(&id) != Some(ServerPhase::Online) {
            return;
        }
        let supervisor = self.clone();
        tokio::spawn(async move {
            let Some(runtime) = &supervisor.inner.runtime else { return };
            if let Err(error) = runtime.send(&id, &line).await {
                log(&format!("server {id}: cannot send console input: {error:#}"));
            }
        });
    }
}
