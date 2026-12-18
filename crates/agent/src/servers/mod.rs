//! Game servers on this machine: installs, starts, watches and stops them, and reports where each one is.
//!
//! The supervisor outlives gateway sessions: servers keep running while the agent reconnects, and the next
//! session gets every server's status at once.

mod browse;
mod console;
mod docker;
mod files;
mod output;
mod patch;
mod stopping;

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::Mutex;
use std::time::Duration;

use anyhow::{Context, Result};
use demand_protocol::v1::{
    ConsoleOutput, FileReply, FileRequest, ServerPhase, ServerSpec, ServerStatus, agent_message,
};
use futures_util::StreamExt;
use tokio::sync::mpsc;

use crate::session::log;
use console::{last_line, telling};
use docker::DockerRuntime;
use files::own;
use output::Output;

/// Console messages waiting for the gateway session before new ones are dropped.
const CONSOLE_BACKLOG: usize = 64;
/// How long the console may keep printing after the process exited.
const DRAIN: Duration = Duration::from_secs(2);
const NO_RUNTIME: &str = "this machine has no container runtime yet: install Docker, or wait for the built-in runtime";

/// Shared by the session and the tasks that watch servers.
#[derive(Clone)]
pub struct Supervisor {
    inner: Arc<Inner>,
}

struct Inner {
    runtime: Option<DockerRuntime>,
    root: PathBuf,
    statuses: Mutex<HashMap<String, ServerStatus>>,
    /// Stop commands by server, for the stop request that comes after start.
    stops: Mutex<HashMap<String, String>>,
    /// Servers asked to stop before their container exists; `run` checks it before each step.
    halted: Mutex<HashSet<String>>,
    /// Deleted servers, whose late reports from a watcher or a start are dropped.
    removed: Mutex<HashSet<String>>,
    output: Mutex<Output>,
    /// Statuses for the gateway session.
    updates: mpsc::UnboundedSender<agent_message::Body>,
    /// Console lines; bounded, since a new session gets the kept lines instead of a backlog.
    console: mpsc::Sender<ConsoleOutput>,
}

/// What the supervisor reports, for the gateway session.
pub struct Feeds {
    pub updates: mpsc::UnboundedReceiver<agent_message::Body>,
    pub console: mpsc::Receiver<ConsoleOutput>,
}

impl Supervisor {
    /// Connects to the runtime and adopts servers that were running before the agent started.
    pub async fn new(data_dir: &Path) -> (Self, Feeds) {
        let (updates, receiver) = mpsc::unbounded_channel();
        let (console, console_receiver) = mpsc::channel(CONSOLE_BACKLOG);
        let runtime = DockerRuntime::connect().await;
        if runtime.is_none() {
            log("no Docker daemon found; servers cannot start on this machine yet");
        }
        let inner = Inner {
            runtime,
            root: data_dir.join("servers"),
            statuses: Mutex::default(),
            stops: Mutex::default(),
            halted: Mutex::default(),
            removed: Mutex::default(),
            output: Mutex::default(),
            updates,
            console,
        };
        let supervisor = Self { inner: Arc::new(inner) };
        supervisor.adopt().await;
        (supervisor, Feeds { updates: receiver, console: console_receiver })
    }

    /// Every server's last status, for a new session.
    pub fn statuses(&self) -> Vec<ServerStatus> {
        lock(&self.inner.statuses).values().cloned().collect()
    }

    /// Every server's kept lines for a new session; dropping the queue under the output lock sends none twice.
    pub fn consoles(&self, queued: &mut mpsc::Receiver<ConsoleOutput>) -> Vec<ConsoleOutput> {
        let output = lock(&self.inner.output);
        while queued.try_recv().is_ok() {}
        output.kept().into_iter().map(|(id, lines)| ConsoleOutput { id, lines }).collect()
    }

    pub fn start(&self, spec: ServerSpec) {
        let supervisor = self.clone();
        tokio::spawn(async move {
            let id = spec.id.clone();
            if let Err(error) = supervisor.run(spec).await {
                supervisor.report(&id, ServerPhase::Failed, &format!("{error:#}"));
            }
        });
    }

    /// Stops the server at once and deletes its data.
    pub fn remove(&self, id: String) {
        let supervisor = self.clone();
        lock(&self.inner.removed).insert(id.clone());
        tokio::spawn(async move {
            let result = async {
                if let Some(runtime) = &supervisor.inner.runtime {
                    runtime.discard(&id).await?;
                }
                let data = supervisor.data(&id)?;
                if tokio::fs::try_exists(&data).await? {
                    tokio::fs::remove_dir_all(&data).await?;
                }
                let _ = tokio::fs::remove_file(supervisor.marker(&id)?).await;
                anyhow::Ok(())
            };
            match result.await {
                Ok(()) => {
                    lock(&supervisor.inner.statuses).remove(&id);
                    lock(&supervisor.inner.output).forget(&id);
                    let _ = supervisor.inner.updates.send(status(&id, ServerPhase::Removed, ""));
                }
                Err(error) => log(&format!("server {id}: cannot remove: {error:#}")),
            }
        });
    }

    /// Runs one file manager operation in the server's data directory and sends the answer back.
    pub fn file(&self, request: FileRequest) {
        let supervisor = self.clone();
        tokio::task::spawn_blocking(move || {
            let result = match (supervisor.data(&request.server_id), request.op) {
                (Ok(data), Some(op)) => browse::run(&data, op),
                (Err(error), _) => demand_protocol::v1::file_reply::Result::Error(format!("{error:#}")),
                (_, None) => demand_protocol::v1::file_reply::Result::Error("unknown file operation".into()),
            };
            let reply = FileReply { request_id: request.request_id, result: Some(result) };
            let _ = supervisor.inner.updates.send(agent_message::Body::FileReply(reply));
        });
    }

    async fn adopt(&self) {
        let Some(runtime) = &self.inner.runtime else { return };
        match runtime.running().await {
            Ok(servers) => {
                for (id, stop) in servers {
                    if !stop.is_empty() {
                        lock(&self.inner.stops).insert(id.clone(), stop);
                    }
                    self.report(&id, ServerPhase::Online, "");
                    self.watch(id);
                }
            }
            Err(error) => log(&format!("cannot list running servers: {error:#}")),
        }
    }

    async fn run(&self, spec: ServerSpec) -> Result<()> {
        let runtime = self.inner.runtime.as_ref().context(NO_RUNTIME)?;
        let phase = self.phase(&spec.id);
        if matches!(phase, Some(ServerPhase::Installing | ServerPhase::Starting | ServerPhase::Online)) {
            return Ok(());
        }
        lock(&self.inner.halted).remove(&spec.id);
        let data = self.data(&spec.id)?;
        tokio::fs::create_dir_all(&data).await.context("cannot create the data directory")?;
        let marker = self.marker(&spec.id)?;
        if let Some(installer) = spec.installer.as_ref().filter(|_| !marker.exists()) {
            self.report(&spec.id, ServerPhase::Installing, "");
            let script = self.inner.root.join(format!("{}.install.sh", spec.id));
            tokio::fs::write(&script, installer.script.replace("\r\n", "\n")).await?;
            let installed = runtime.install(&spec, installer, &data, &script).await;
            let _ = tokio::fs::remove_file(&script).await;
            let (exit, output) = installed?;
            if exit.code != 0 {
                anyhow::bail!("the installer exited with code {}: {}", exit.code, last_line(&output));
            }
        }
        tokio::fs::write(&marker, b"").await?;
        if self.halted(&spec.id) {
            return Ok(());
        }
        self.report(&spec.id, ServerPhase::Starting, "");
        let skipped = patch::apply(&data, &spec.files).await?;
        if !skipped.is_empty() {
            log(&format!("server {}: left {} as they are (parser not supported yet)", spec.id, skipped.join(", ")));
        }
        own(&data).await?;
        lock(&self.inner.stops).insert(spec.id.clone(), spec.stop.clone());
        if self.halted(&spec.id) {
            return Ok(());
        }
        runtime.start(&spec, &data).await?;
        self.watch_with(spec.id, spec.done);
        Ok(())
    }

    fn watch(&self, id: String) {
        self.watch_with(id, Vec::new());
    }

    /// Follows the console until a `done` line, then waits for the process to exit.
    fn watch_with(&self, id: String, done: Vec<String>) {
        let supervisor = self.clone();
        tokio::spawn(async move {
            let Some(runtime) = &supervisor.inner.runtime else { return };
            let console = runtime.console(&id);
            let exited = runtime.exited(&id);
            tokio::pin!(console, exited);
            let mut last = String::new();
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
                    Some(chunk) = console.next() => take(supervisor.print(&id, |output| output.push(&id, &chunk))),
                }
            };
            // The log stream ends soon after the process; its last lines often say why it stopped.
            while let Ok(Some(chunk)) = tokio::time::timeout(DRAIN, console.next()).await {
                take(supervisor.print(&id, |output| output.push(&id, &chunk)));
            }
            take(supervisor.print(&id, |output| output.flush(&id)));
            let _ = runtime.discard(&id).await;
            let stopping = supervisor.phase(&id) == Some(ServerPhase::Stopping);
            match exit {
                Ok(exit) if exit.code == 0 || stopping => supervisor.report(&id, ServerPhase::Offline, ""),
                Ok(exit) => {
                    supervisor.report(&id, ServerPhase::Failed, &format!("exited with code {}: {last}", exit.code))
                }
                Err(error) => supervisor.report(&id, ServerPhase::Failed, &format!("{error:#}")),
            }
        });
    }

    /// Whether a stop or a removal came while `run` was installing or preparing; reports it stopped if so.
    fn halted(&self, id: &str) -> bool {
        let removed = lock(&self.inner.removed).contains(id);
        let halted = lock(&self.inner.halted).remove(id);
        if halted && !removed {
            self.report(id, ServerPhase::Offline, "");
        }
        halted || removed
    }

    fn phase(&self, id: &str) -> Option<ServerPhase> {
        lock(&self.inner.statuses).get(id).map(ServerStatus::phase)
    }

    fn report(&self, id: &str, phase: ServerPhase, detail: &str) {
        if lock(&self.inner.removed).contains(id) {
            return;
        }
        let update = ServerStatus { id: id.to_owned(), phase: phase.into(), detail: detail.to_owned() };
        lock(&self.inner.statuses).insert(id.to_owned(), update.clone());
        let _ = self.inner.updates.send(agent_message::Body::ServerStatus(update));
    }

    /// The server's data directory; ids come from the control plane, so they are checked to be plain.
    fn data(&self, id: &str) -> Result<PathBuf> {
        anyhow::ensure!(
            !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'),
            "invalid server id {id:?}"
        );
        Ok(self.inner.root.join(id))
    }

    /// Kept beside the data, where the game cannot write it.
    fn marker(&self, id: &str) -> Result<PathBuf> {
        Ok(self.data(id)?.with_extension("installed"))
    }
}

fn status(id: &str, phase: ServerPhase, detail: &str) -> agent_message::Body {
    agent_message::Body::ServerStatus(ServerStatus {
        id: id.to_owned(),
        phase: phase.into(),
        detail: detail.to_owned(),
    })
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}
