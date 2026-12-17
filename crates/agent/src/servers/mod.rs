//! Game servers on this machine: installs, starts, watches and stops them, and reports where each one is.
//!
//! The supervisor outlives gateway sessions: servers keep running while the agent reconnects, and the next
//! session gets every server's status at once.

mod docker;
mod patch;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::Mutex;
use std::time::Duration;

use anyhow::{Context, Result};
use demand_protocol::v1::{ServerPhase, ServerSpec, ServerStatus};
use futures_util::StreamExt;
use tokio::sync::mpsc;

use crate::session::log;
use docker::{CONTAINER_USER, DockerRuntime};

/// How long a server may take to stop after its stop command before it is killed.
const STOP_GRACE: Duration = Duration::from_secs(60);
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
    updates: mpsc::UnboundedSender<ServerStatus>,
}

impl Supervisor {
    /// Connects to the runtime and adopts servers that were running before the agent started.
    pub async fn new(data_dir: &Path) -> (Self, mpsc::UnboundedReceiver<ServerStatus>) {
        let (updates, receiver) = mpsc::unbounded_channel();
        let runtime = DockerRuntime::connect().await;
        if runtime.is_none() {
            log("no Docker daemon found; servers cannot start on this machine yet");
        }
        let inner = Inner {
            runtime,
            root: data_dir.join("servers"),
            statuses: Mutex::default(),
            stops: Mutex::default(),
            updates,
        };
        let supervisor = Self { inner: Arc::new(inner) };
        supervisor.adopt().await;
        (supervisor, receiver)
    }

    /// Every server's last status, for a new session.
    pub fn statuses(&self) -> Vec<ServerStatus> {
        lock(&self.inner.statuses).values().cloned().collect()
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

    pub fn stop(&self, id: String, kill: bool) {
        let supervisor = self.clone();
        tokio::spawn(async move {
            if let Err(error) = supervisor.halt(&id, kill).await {
                log(&format!("server {id}: {error:#}"));
            }
        });
    }

    /// Stops the server at once and deletes its data.
    pub fn remove(&self, id: String) {
        let supervisor = self.clone();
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
                    let _ = supervisor.inner.updates.send(status(&id, ServerPhase::Removed, ""));
                }
                Err(error) => supervisor.report(&id, ServerPhase::Failed, &format!("cannot remove: {error:#}")),
            }
        });
    }

    async fn adopt(&self) {
        let Some(runtime) = &self.inner.runtime else { return };
        match runtime.running().await {
            Ok(ids) => {
                for id in ids {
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
        own(&data).await?;
        self.report(&spec.id, ServerPhase::Starting, "");
        let skipped = patch::apply(&data, &spec.files).await?;
        if !skipped.is_empty() {
            log(&format!("server {}: left {} as they are (parser not supported yet)", spec.id, skipped.join(", ")));
        }
        lock(&self.inner.stops).insert(spec.id.clone(), spec.stop.clone());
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
            let exit = loop {
                tokio::select! {
                    exit = &mut exited => break exit,
                    Some(chunk) = console.next() => {
                        for line in chunk.lines().map(str::trim).filter(|line| telling(line)) {
                            last = line.chars().take(300).collect();
                            if supervisor.phase(&id) == Some(ServerPhase::Starting)
                                && done.iter().any(|marker| line.contains(marker.as_str()))
                            {
                                supervisor.report(&id, ServerPhase::Online, "");
                            }
                        }
                    }
                }
            };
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

    async fn halt(&self, id: &str, kill: bool) -> Result<()> {
        let runtime = self.inner.runtime.as_ref().context(NO_RUNTIME)?;
        if !matches!(self.phase(id), Some(ServerPhase::Starting | ServerPhase::Online | ServerPhase::Stopping)) {
            return Ok(());
        }
        self.report(id, ServerPhase::Stopping, "");
        let stop = lock(&self.inner.stops).get(id).cloned().unwrap_or_else(|| "^SIGTERM".into());
        if kill {
            return runtime.signal(id, "SIGKILL").await;
        }
        match stop.strip_prefix('^') {
            Some(signal) => runtime.signal(id, &signal_name(signal)).await?,
            None => runtime.send(id, &stop).await?,
        }
        tokio::time::sleep(STOP_GRACE).await;
        if self.phase(id) == Some(ServerPhase::Stopping) {
            log(&format!("server {id} did not stop within {}s; killing it", STOP_GRACE.as_secs()));
            runtime.signal(id, "SIGKILL").await?;
        }
        Ok(())
    }

    fn phase(&self, id: &str) -> Option<ServerPhase> {
        lock(&self.inner.statuses).get(id).map(ServerStatus::phase)
    }

    fn report(&self, id: &str, phase: ServerPhase, detail: &str) {
        let update = status(id, phase, detail);
        lock(&self.inner.statuses).insert(id.to_owned(), update.clone());
        let _ = self.inner.updates.send(update);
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

fn status(id: &str, phase: ServerPhase, detail: &str) -> ServerStatus {
    ServerStatus { id: id.to_owned(), phase: phase.into(), detail: detail.to_owned() }
}

/// Wings' spellings: `^C` and `^SIGINT` interrupt; unknown names kill.
fn signal_name(signal: &str) -> String {
    match signal.to_ascii_uppercase().as_str() {
        "C" | "SIGINT" => "SIGINT".into(),
        "SIGTERM" => "SIGTERM".into(),
        "SIGABRT" => "SIGABRT".into(),
        _ => "SIGKILL".into(),
    }
}

fn last_line(output: &str) -> String {
    output.lines().map(str::trim).rfind(|line| telling(line)).unwrap_or_default().chars().take(300).collect()
}

/// A console line worth showing as the reason of a failure: not blank and not a stack frame
/// such as Java's `at …` and `... 28 more`, which end most crash logs and say nothing alone.
fn telling(line: &str) -> bool {
    !line.is_empty() && !line.starts_with("at ") && !line.starts_with("...")
}

/// Gives the data to the user the game runs as; installers run as root and leave root-owned files.
async fn own(data: &Path) -> Result<()> {
    let data = data.to_owned();
    tokio::task::spawn_blocking(move || chown_tree(&data)).await?.context("cannot hand the data to the game user")
}

fn chown_tree(path: &Path) -> std::io::Result<()> {
    std::os::unix::fs::lchown(path, Some(CONTAINER_USER), Some(CONTAINER_USER))?;
    if path.symlink_metadata()?.is_dir() {
        for entry in std::fs::read_dir(path)? {
            chown_tree(&entry?.path())?;
        }
    }
    Ok(())
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}
