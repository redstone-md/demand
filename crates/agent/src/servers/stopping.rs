//! Stopping servers and typing into their consoles.

use std::collections::hash_map::Entry;
use std::time::Duration;

use anyhow::{Context, Result};
use demand_protocol::v1::ServerPhase;

use super::console::signal_name;
use super::{NO_RUNTIME, Supervisor, lock};
use crate::session::log;

/// How long a server may take to stop after its stop command before it is killed.
const STOP_GRACE: Duration = Duration::from_secs(60);
/// How often a start looks whether the stop before it is over.
const POLL: Duration = Duration::from_millis(200);
/// Longer console input is refused: no game reads a line this long.
const MAX_INPUT: usize = 1000;

/// The only start of a server that goes on, until it drops.
pub(super) struct Turn {
    supervisor: Supervisor,
    id: String,
}

impl Drop for Turn {
    fn drop(&mut self) {
        lock(&self.supervisor.inner.awaiting).remove(&self.id);
    }
}

impl Supervisor {
    pub fn stop(&self, id: String, kill: bool) {
        let supervisor = self.clone();
        tokio::spawn(async move {
            if let Err(error) = supervisor.halt(&id, kill).await {
                log(&format!("server {id}: {error:#}"));
            }
        });
    }

    /// Waits while the server stops: it still writes its world, and a start would remove its container. `None` when
    /// another start goes on already, a later stop called this one off or the stop does not end.
    pub(super) async fn turn(&self, id: &str) -> Option<Turn> {
        match lock(&self.inner.awaiting).entry(id.to_owned()) {
            Entry::Occupied(mut other) => {
                other.insert(false);
                return None;
            }
            Entry::Vacant(free) => free.insert(false),
        };
        let turn = Turn { supervisor: self.clone(), id: id.to_owned() };
        let ended = async {
            while self.phase(id) == Some(ServerPhase::Stopping) {
                tokio::time::sleep(POLL).await;
            }
        };
        if tokio::time::timeout(STOP_GRACE * 2, ended).await.is_err() {
            // Not a failure of the server: the phase stays, so that no other start removes its container either.
            log(&format!("server {id}: it is still stopping, so it was not started"));
            return None;
        }
        let called_off = lock(&self.inner.awaiting).get(id).copied().unwrap_or_default();
        (!called_off).then_some(turn)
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
        if let Some(called_off) = lock(&self.inner.awaiting).get_mut(id) {
            *called_off = true;
        }
        // The container may not exist yet: `run` sees the mark before it creates one.
        if phase != Some(ServerPhase::Online) {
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

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use tokio::sync::mpsc;

    use super::super::{Inner, ProxiedPorts};
    use super::*;

    #[tokio::test]
    async fn one_start_waits_until_the_server_stopped() {
        let root = std::env::temp_dir().join(format!("demand-stopping-{}", std::process::id()));
        let (updates, _receiver) = mpsc::unbounded_channel();
        let inner = Inner::new(None, &root, updates, mpsc::channel(1).0, ProxiedPorts::default());
        let supervisor = Supervisor { inner: Arc::new(inner) };
        supervisor.report("s1", ServerPhase::Stopping, "");

        let waiting = supervisor.clone();
        let first = tokio::spawn(async move { waiting.turn("s1").await });
        tokio::time::sleep(POLL).await;
        assert!(supervisor.turn("s1").await.is_none(), "a second start leaves it to the first");
        assert!(!first.is_finished());

        supervisor.report("s1", ServerPhase::Offline, "");
        let turn = first.await.unwrap();
        assert!(turn.is_some());
        assert!(supervisor.turn("s1").await.is_none(), "the first has not reported yet");
        drop(turn);

        supervisor.report("s1", ServerPhase::Stopping, "");
        let waiting = supervisor.clone();
        let late = tokio::spawn(async move { waiting.turn("s1").await });
        tokio::time::sleep(POLL).await;
        *lock(&supervisor.inner.awaiting).get_mut("s1").unwrap() = true;
        supervisor.report("s1", ServerPhase::Offline, "");
        assert!(late.await.unwrap().is_none(), "a stop calls a waiting start off");
        assert!(lock(&supervisor.inner.awaiting).is_empty());
    }
}
