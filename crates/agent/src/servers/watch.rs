//! Following one running server: its console until a `done` line, then its exit, which is a stop, or a crash
//! when nobody asked for it.

use std::time::Duration;

use demand_protocol::v1::ServerPhase;
use futures_util::StreamExt;

use super::console::telling;
use super::mend::Started;
use super::players::Probe;
use super::{Supervisor, lock, steam_door};
use crate::session::log;

/// How long the console may keep printing after the process exited.
const DRAIN: Duration = Duration::from_secs(2);

impl Supervisor {
    /// Takes over the servers that ran before the agent started.
    pub(super) async fn adopt(&self) {
        let Some(runtime) = &self.inner.runtime else { return };
        match runtime.running().await {
            Ok(servers) => {
                for server in servers {
                    if !server.stop.is_empty() {
                        lock(&self.inner.stops).insert(server.id.clone(), server.stop);
                    }
                    self.report(&server.id, ServerPhase::Online, "");
                    self.watch(server.id, None, server.probe);
                }
            }
            Err(error) => log(&format!("cannot list running servers: {error:#}")),
        }
    }

    /// Follows the console until one of the `done` lines of a server just started, then waits for the process
    /// to exit; counts players and measures the server meanwhile. `started` is `None` for a server adopted while it ran.
    pub(super) fn watch(&self, id: String, started: Option<Started>, probe: Option<Probe>) {
        let supervisor = self.clone();
        tokio::spawn(async move {
            let Some(runtime) = &supervisor.inner.runtime else { return };
            let poller = probe.map(|probe| tokio::spawn(supervisor.clone().poll_players(id.clone(), probe)));
            let meter = tokio::spawn(supervisor.clone().meter(id.clone()));
            let console = runtime.console(&id, started.is_some());
            let exited = runtime.exited(&id);
            let door = async {
                steam_door::keep(runtime, &id).await;
                std::future::pending::<()>().await
            };
            tokio::pin!(console, exited, door);
            let mut last = String::new();
            let done: Vec<String> = started.iter().flat_map(|started| started.spec.done.clone()).collect();
            let mut take = |lines: Vec<String>| {
                for line in lines.iter().map(|line| line.trim()).filter(|line| telling(line)) {
                    last = line.chars().take(300).collect();
                    if supervisor.phase(&id) == Some(ServerPhase::Starting)
                        && done.iter().any(|marker| line.contains(marker.as_str()))
                    {
                        supervisor.report(&id, ServerPhase::Online, "");
                    }
                }
            };
            let exit = loop {
                tokio::select! {
                    exit = &mut exited => break exit,
                    () = &mut door => {}
                    Some(chunk) = console.next() => take(supervisor.print(&id, |output| output.push(&id, &chunk))),
                }
            };
            meter.abort();
            supervisor.unmeter(&id);
            // The log stream ends soon after the process; its last lines often say why it stopped.
            while let Ok(Some(chunk)) = tokio::time::timeout(DRAIN, console.next()).await {
                take(supervisor.print(&id, |output| output.push(&id, &chunk)));
            }
            take(supervisor.print(&id, |output| output.flush(&id)));
            if let Some(poller) = poller {
                poller.abort();
            }
            let ending = runtime.ending(&id).await;
            let _ = runtime.discard(&id).await;
            let phase = supervisor.phase(&id);
            match exit {
                // A clean exit while online is a stop from inside the game, such as an operator's `/stop`. One
                // before the server was ready is not: Minecraft leaves that way when its EULA is not accepted.
                Ok(exit)
                    if phase == Some(ServerPhase::Stopping)
                        || (exit.code == 0 && phase != Some(ServerPhase::Starting)) =>
                {
                    supervisor.report(&id, ServerPhase::Offline, "");
                }
                Ok(exit) => {
                    if let Some(started) = started.filter(|_| phase == Some(ServerPhase::Starting))
                        && supervisor.mend(started, &exit, &ending).await
                    {
                        return;
                    }
                    supervisor.ended(&id, &exit, &ending);
                    let detail = if ending.oom_killed {
                        format!("killed for using too much memory: {last}")
                    } else {
                        format!("exited with code {}: {last}", exit.code)
                    };
                    supervisor.report(&id, ServerPhase::Failed, &detail);
                }
                Err(error) => {
                    supervisor.start_failed(&id, &error);
                    supervisor.report(&id, ServerPhase::Failed, &format!("{error:#}"));
                }
            }
        });
    }
}
