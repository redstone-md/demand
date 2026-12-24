//! Game servers on this machine: installs, starts, watches and stops them, and reports where each one is.
//!
//! The supervisor outlives gateway sessions: servers keep running while the agent reconnects, and the next
//! session gets every server's status at once.

mod backups;
mod browse;
mod checks;
mod console;
mod copies;
mod crashes;
mod digests;
mod docker;
mod fetch;
mod files;
mod java_agent;
mod output;
mod packs;
mod patch;
mod players;
mod publish;
mod removal;
mod requests;
mod saving;
mod status;
mod stopping;
mod trees;
mod watch;

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::Mutex;

use anyhow::{Context, Result};
use demand_agent::bridge::proxy::ProxiedPorts;
use demand_agent::transfer::{Homes, Vault};
use demand_protocol::v1::{ConsoleOutput, HomePlace, ServerPhase, ServerSpec, ServerStatus, agent_message};
use tokio::sync::mpsc;

use crate::session::log;
use checks::Checks;
use crashes::{Crashes, InstallFailed};
use docker::DockerRuntime;
pub use fetch::reach as reach_gateway;
use files::own;
use output::Output;
use players::Probe;
pub use players::queries;

/// Console messages waiting for the gateway session before new ones are dropped.
const CONSOLE_BACKLOG: usize = 64;
const NO_RUNTIME: &str = "this machine has no container runtime yet: install Docker, or wait for the built-in runtime";

/// Shared by the session and the tasks that watch servers.
#[derive(Clone)]
pub struct Supervisor {
    inner: Arc<Inner>,
}

struct Inner {
    runtime: Option<DockerRuntime>,
    root: PathBuf,
    /// rustic's cache of repository indexes and trees.
    cache: PathBuf,
    statuses: Mutex<HashMap<String, ServerStatus>>,
    /// Stop commands by server, for the stop request that comes after start.
    stops: Mutex<HashMap<String, String>>,
    /// Servers asked to stop before their container exists; `run` checks it before each step.
    halted: Mutex<HashSet<String>>,
    /// Servers with a start that waits for the stop before it.
    awaiting: Mutex<HashSet<String>>,
    /// Deleted servers, whose late reports from a watcher or a start are dropped.
    removed: Mutex<HashSet<String>>,
    /// Servers with a backup, restore or copy running; they cannot start meanwhile.
    backups: Mutex<HashSet<String>>,
    /// The check of a backup that runs; unlike the others it never keeps a server from starting.
    checks: Checks,
    /// The program that runs backup requests; the agent itself unless a test sets another.
    worker: Option<PathBuf>,
    /// Running servers whose files are being read for a copy.
    reading: Mutex<HashSet<String>>,
    /// Copies of servers beside the live data.
    vault: Vault,
    /// Where each server lives, as control last said.
    homes: Homes,
    /// Servers whose start is under way; a backup cannot claim them until it ends.
    launching: Mutex<HashSet<String>>,
    /// Running backup workers by request id, for fresh drive tokens from the gateway.
    tokens: Mutex<HashMap<u64, mpsc::UnboundedSender<String>>>,
    output: Mutex<Output>,
    crashes: Mutex<Crashes>,
    /// Statuses for the gateway session.
    updates: mpsc::UnboundedSender<agent_message::Body>,
    /// Console lines; bounded, since a new session gets the kept lines instead of a backlog.
    console: mpsc::Sender<ConsoleOutput>,
    /// Game ports behind a bridge that sends PROXY headers; the player counter sends one too.
    proxied: ProxiedPorts,
}

impl Inner {
    fn new(
        runtime: Option<DockerRuntime>,
        data_dir: &Path,
        updates: mpsc::UnboundedSender<agent_message::Body>,
        console: mpsc::Sender<ConsoleOutput>,
        proxied: ProxiedPorts,
    ) -> Self {
        let root = data_dir.join("servers");
        let vault = Vault::new(root.clone());
        Self {
            runtime,
            homes: Homes::open(vault.root().join("homes.json")),
            vault,
            root,
            cache: data_dir.join("cache"),
            statuses: Mutex::default(),
            stops: Mutex::default(),
            halted: Mutex::default(),
            awaiting: Mutex::default(),
            removed: Mutex::default(),
            backups: Mutex::default(),
            checks: Checks::default(),
            worker: None,
            reading: Mutex::default(),
            launching: Mutex::default(),
            tokens: Mutex::default(),
            output: Mutex::default(),
            crashes: Mutex::default(),
            updates,
            console,
            proxied,
        }
    }
}

/// What the supervisor reports, for the gateway session.
pub struct Feeds {
    pub updates: mpsc::UnboundedReceiver<agent_message::Body>,
    pub console: mpsc::Receiver<ConsoleOutput>,
}

impl Supervisor {
    /// Connects to the runtime and adopts servers that were running before the agent started.
    pub async fn new(data_dir: &Path, proxied: ProxiedPorts) -> (Self, Feeds) {
        let (updates, receiver) = mpsc::unbounded_channel();
        let (console, console_receiver) = mpsc::channel(CONSOLE_BACKLOG);
        let runtime = DockerRuntime::connect().await;
        if runtime.is_none() {
            log("no Docker daemon found; servers cannot start on this machine yet");
        }
        let inner = Inner::new(runtime, data_dir, updates, console, proxied);
        let supervisor = Self { inner: Arc::new(inner) };
        supervisor.sweep_checks();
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
        self.revive(&spec.id);
        let supervisor = self.clone();
        tokio::spawn(async move {
            let id = spec.id.clone();
            if let Err(error) = supervisor.run(spec).await {
                supervisor.start_failed(&id, &error);
                supervisor.report(&id, ServerPhase::Failed, &format!("{error:#}"));
            }
        });
    }

    async fn adopt(&self) {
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

    async fn run(&self, spec: ServerSpec) -> Result<()> {
        let runtime = self.inner.runtime.as_ref().context(NO_RUNTIME)?;
        let _launch = self.launch(&spec.id)?;
        lock(&self.inner.halted).remove(&spec.id);
        if !self.stopped(&spec.id).await? {
            return Ok(());
        }
        let phase = self.phase(&spec.id);
        if matches!(phase, Some(ServerPhase::Installing | ServerPhase::Starting | ServerPhase::Online))
            || self.halted(&spec.id)
        {
            return Ok(());
        }
        let data = self.data(&spec.id)?;
        anyhow::ensure!(self.inner.homes.may_start(&spec.id, spec.epoch), "this server lives on another machine now");
        if spec.epoch > 0 {
            self.inner.homes.learn(&spec.id, spec.epoch, HomePlace::Here)?;
        }
        tokio::fs::create_dir_all(&data).await.context("cannot create the data directory")?;
        let marker = self.marker(&spec.id)?;
        let needs = match &spec.pack {
            Some(pack) => packs::needs(&data, pack).await?,
            None => packs::Needs::default(),
        };
        if needs.files && spec.pack.as_ref().is_some_and(|pack| pack.unresolved) {
            // Reported as an install that failed, which has Demand look the files up at the next start.
            self.report(&spec.id, ServerPhase::Installing, "");
            anyhow::bail!(packs::UNRESOLVED);
        }
        let brought = spec.pack.as_ref().filter(|pack| pack.from_installer);
        // Such a pack is all the installer brings; data that has it needs no other run on a new machine.
        let install = if brought.is_some() { needs.files } else { needs.loader || !marker.exists() };
        if let Some(installer) = spec.installer.as_ref().filter(|_| install) {
            self.report(&spec.id, ServerPhase::Installing, "");
            if let Some(pack) = brought {
                self.make_way(&spec.id, &data, pack).await?;
            } else if needs.loader {
                packs::note_loader(&data, "").await?;
            }
            let script = self.inner.root.join(format!("{}.install.sh", spec.id));
            tokio::fs::write(&script, installer.script.replace("\r\n", "\n")).await?;
            let installed = runtime.install(&spec, installer, &data, &script).await;
            let _ = tokio::fs::remove_file(&script).await;
            let (exit, output) = installed?;
            if exit.code != 0 {
                return Err(InstallFailed::new(exit, &output).into());
            }
            if let Some(pack) = brought {
                packs::adopt(&data, pack).await?;
            }
        }
        tokio::fs::write(&marker, b"").await?;
        if let Some(pack) = &spec.pack
            && needs.loader
            && !pack.from_installer
            && spec.installer.is_some()
        {
            packs::note_loader(&data, &pack.loader).await?;
        }
        if self.halted(&spec.id) {
            return Ok(());
        }
        if let Some(pack) = spec.pack.clone()
            && needs.files
            && !pack.from_installer
        {
            self.report(&spec.id, ServerPhase::Installing, "");
            let installed = self.install_pack(&spec.id, &data, pack).await?;
            if self.halted(&spec.id) || !installed {
                return Ok(());
            }
        }
        self.report(&spec.id, ServerPhase::Starting, "");
        let skipped = patch::apply(&data, &spec.files).await?;
        if !skipped.is_empty() {
            log(&format!("server {}: settings not written: {}", spec.id, skipped.join("; ")));
        }
        own(&data).await?;
        lock(&self.inner.stops).insert(spec.id.clone(), spec.stop.clone());
        if self.halted(&spec.id) {
            return Ok(());
        }
        let agent = java_agent::prepare(&self.inner.root, spec.java_agent.as_ref()).await?;
        runtime.start(&spec, &data, &files::passwd(&self.inner.root).await?, agent.as_ref()).await?;
        let probe = Probe::of(&spec);
        self.watch(spec.id, Some(spec.done), probe);
        Ok(())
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

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}
