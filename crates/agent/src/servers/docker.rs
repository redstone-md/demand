//! The container runtime: the host's Docker, as on Unraid, TrueNAS and CasaOS, or its Podman, through the socket
//! where either answers Docker's requests.
//!
//! Containers are named `demand-<server id>` and labelled with the id, so the agent finds them again after
//! a restart. The data directory is bind-mounted where Pterodactyl images expect it.

mod engine;
mod inspect;
mod stats;
#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::path::Path;
use std::time::Duration;

use anyhow::{Context, Result};
use bollard::Docker;
use bollard::container::LogOutput;
use bollard::errors::Error as DockerError;
use bollard::models::{ContainerCreateBody, ContainerSummaryStateEnum, HostConfig};
use bollard::query_parameters::{
    AttachContainerOptionsBuilder, CreateContainerOptionsBuilder, CreateImageOptionsBuilder,
    KillContainerOptionsBuilder, ListContainersOptionsBuilder, LogsOptionsBuilder, RemoveContainerOptionsBuilder,
};
use demand_protocol::container_memory_mb;
use demand_protocol::v1::{Installer, ServerSpec};
use futures_util::{Stream, StreamExt};
use tokio::io::AsyncWriteExt;

pub use engine::Engine;
pub use inspect::Ending;
pub use stats::Counters;

use super::java_agent::Prepared;
use super::players::Probe;
use super::publish::published;
use super::steam_door;

/// The user Pterodactyl images run as; the data directory belongs to it.
pub const CONTAINER_USER: u32 = 988;
const LABEL: &str = "demand.server";
/// The egg's stop command, kept on the container so a restarted agent stops an adopted server the same way.
const STOP_LABEL: &str = "demand.stop";
/// How the agent counts the server's players, for the same reason.
const PLAYERS_LABEL: &str = "demand.players";
/// Wings' default; enough for JVM threads, not for a fork bomb.
const PIDS_LIMIT: i64 = 512;
/// Images leave files in `/tmp` that the game's user cannot overwrite, and Valheim's crashes without them.
/// Java loads libraries it unpacks there, hence `exec`.
const TMP: &str = "rw,exec,nosuid,size=512m";

/// How long a console line has to reach the game.
const DELIVERY: Duration = Duration::from_millis(300);

pub struct DockerRuntime {
    docker: Docker,
    engine: Engine,
}

/// A server container found running when the agent starts.
pub struct Running {
    pub id: String,
    pub stop: String,
    pub probe: Option<Probe>,
}

/// How a container ended.
#[derive(Debug)]
pub struct Exit {
    pub code: i64,
}

impl DockerRuntime {
    pub fn engine(&self) -> Engine {
        self.engine
    }

    /// Podman keeps containers from the host's folders where SELinux is on, unless told otherwise; Docker does not.
    fn security(&self) -> Option<Vec<String>> {
        (self.engine == Engine::Podman).then(|| vec!["label=disable".to_owned()])
    }

    /// The servers whose containers are running now.
    pub async fn running(&self) -> Result<Vec<Running>> {
        let filters = HashMap::from([("label", vec![LABEL])]);
        let options = ListContainersOptionsBuilder::new().all(true).filters(&filters).build();
        let containers = self.docker.list_containers(Some(options)).await.context("cannot list containers")?;
        Ok(containers
            .into_iter()
            .filter(|container| container.state == Some(ContainerSummaryStateEnum::RUNNING))
            .filter_map(|container| {
                let mut labels = container.labels?;
                Some(Running {
                    id: labels.remove(LABEL)?,
                    stop: labels.remove(STOP_LABEL).unwrap_or_default(),
                    probe: labels.get(PLAYERS_LABEL).and_then(|label| Probe::parse(label)),
                })
            })
            .collect())
    }

    /// Pulls `reference` unless the daemon has it.
    pub async fn pull(&self, reference: &str) -> Result<()> {
        if self.docker.inspect_image(reference, None::<bollard::query_parameters::InspectImageOptions>).await.is_ok() {
            return Ok(());
        }
        let options = CreateImageOptionsBuilder::new().from_image(reference).build();
        let mut progress = self.docker.create_image(Some(options), None, None);
        while let Some(step) = progress.next().await {
            step.with_context(|| format!("cannot pull {reference}"))?;
        }
        Ok(())
    }

    /// Runs the egg's installer with the data at `/mnt/server` and waits for it, returning its exit and output tail.
    pub async fn install(
        &self,
        spec: &ServerSpec,
        installer: &Installer,
        data: &Path,
        script: &Path,
    ) -> Result<(Exit, String)> {
        self.pull(&installer.image).await?;
        let name = format!("demand-install-{}", spec.id);
        self.remove(&name).await?;
        let body = ContainerCreateBody {
            image: Some(installer.image.clone()),
            entrypoint: Some(vec![installer.entrypoint.clone()]),
            cmd: Some(vec!["/mnt/install/install.sh".into()]),
            env: Some(environment(spec)),
            labels: Some(HashMap::from([(format!("{LABEL}.installer"), spec.id.clone())])),
            host_config: Some(HostConfig {
                binds: Some(vec![
                    format!("{}:/mnt/server", data.display()),
                    format!("{}:/mnt/install/install.sh:ro", script.display()),
                ]),
                memory: Some(bytes(spec.memory_mb.max(1024))),
                security_opt: self.security(),
                ..HostConfig::default()
            }),
            ..ContainerCreateBody::default()
        };
        self.create(&name, body).await?;
        self.docker.start_container(&name, None).await.context("cannot start the installer")?;
        let exit = self.wait(&name).await;
        let output = self.tail(&name).await;
        self.remove(&name).await?;
        Ok((exit?, output))
    }

    /// Creates and starts the server's container, replacing an old one of the same server. `passwd` names its user.
    pub async fn start(&self, spec: &ServerSpec, data: &Path, passwd: &Path, agent: Option<&Prepared>) -> Result<()> {
        self.pull(&spec.image).await?;
        let name = container(&spec.id);
        self.remove(&name).await?;
        let ports = published(spec, self.engine);
        let mut env = environment(spec);
        steam_door::show(spec, &mut env);
        let mut binds =
            vec![format!("{}:/home/container", data.display()), format!("{}:/etc/passwd:ro", passwd.display())];
        if let Some(agent) = agent {
            agent.add_to(&mut env);
            binds.push(agent.bind());
        }
        let body = ContainerCreateBody {
            image: Some(spec.image.clone()),
            user: Some(format!("{CONTAINER_USER}:{CONTAINER_USER}")),
            env: Some(env),
            labels: Some(labels(spec)),
            exposed_ports: Some(ports.keys().cloned().collect()),
            tty: Some(true),
            open_stdin: Some(true),
            attach_stdin: Some(true),
            host_config: Some(HostConfig {
                binds: Some(binds),
                tmpfs: Some(HashMap::from([("/tmp".into(), TMP.into())])),
                memory: Some(bytes(container_memory_mb(spec.memory_mb))),
                memory_swap: Some(bytes(container_memory_mb(spec.memory_mb))),
                pids_limit: Some(PIDS_LIMIT),
                port_bindings: Some(ports),
                security_opt: self.security(),
                ..HostConfig::default()
            }),
            ..ContainerCreateBody::default()
        };
        self.create(&name, body).await?;
        self.docker.start_container(&name, None).await.context("cannot start the server")?;
        Ok(())
    }

    /// The console line by line: from the container's start when it was `just_started`, so a server that dies at
    /// once still leaves its reason, else from now on.
    pub fn console(&self, id: &str, just_started: bool) -> impl Stream<Item = String> + use<> {
        let tail = if just_started { "all" } else { "0" };
        let options = LogsOptionsBuilder::new().follow(true).stdout(true).stderr(true).tail(tail).build();
        self.docker
            .logs(&container(id), Some(options))
            .filter_map(|chunk| async move { chunk.ok().map(|chunk| text(&chunk)) })
    }

    /// Waits for the server's container to exit.
    pub async fn exited(&self, id: &str) -> Result<Exit> {
        self.wait(&container(id)).await
    }

    /// Writes a line to the server's console.
    pub async fn send(&self, id: &str, line: &str) -> Result<()> {
        // Podman hangs up at once on someone who only writes.
        let listens = self.engine == Engine::Podman;
        let options = AttachContainerOptionsBuilder::new().stdin(true).stdout(listens).stream(true).build();
        let mut attached =
            self.docker.attach_container(&container(id), Some(options)).await.context("cannot attach")?;
        attached.input.write_all(format!("{line}\n").as_bytes()).await?;
        attached.input.shutdown().await?;
        // A connection dropped too early takes the line with it. Docker closes it once the line is through;
        // Podman goes on with the output.
        let through = async { while attached.output.next().await.is_some() {} };
        let _ = tokio::time::timeout(DELIVERY, through).await;
        Ok(())
    }

    /// Sends `signal`, such as `SIGKILL`, to the server's process.
    pub async fn signal(&self, id: &str, signal: &str) -> Result<()> {
        let options = KillContainerOptionsBuilder::new().signal(signal).build();
        match self.docker.kill_container(&container(id), Some(options)).await {
            Ok(()) | Err(DockerError::DockerResponseServerError { status_code: 404 | 409, .. }) => Ok(()),
            Err(error) => Err(error).context("cannot signal the server"),
        }
    }

    /// Removes the server's container, running or not.
    pub async fn discard(&self, id: &str) -> Result<()> {
        self.remove(&container(id)).await
    }

    async fn create(&self, name: &str, body: ContainerCreateBody) -> Result<()> {
        let options = CreateContainerOptionsBuilder::new().name(name).build();
        self.docker.create_container(Some(options), body).await.with_context(|| format!("cannot create {name}"))?;
        Ok(())
    }

    async fn remove(&self, name: &str) -> Result<()> {
        let options = RemoveContainerOptionsBuilder::new().force(true).build();
        match self.docker.remove_container(name, Some(options)).await {
            Ok(()) | Err(DockerError::DockerResponseServerError { status_code: 404, .. }) => Ok(()),
            Err(error) => Err(error).with_context(|| format!("cannot remove {name}")),
        }
    }

    async fn wait(&self, name: &str) -> Result<Exit> {
        match self.docker.wait_container(name, None).next().await {
            Some(Ok(response)) => Ok(Exit { code: response.status_code }),
            Some(Err(DockerError::DockerContainerWaitError { code, .. })) => Ok(Exit { code }),
            Some(Err(error)) => Err(error).context("cannot wait for the container"),
            None => Ok(Exit { code: -1 }),
        }
    }

    /// The last lines a stopped container printed, for an error message.
    async fn tail(&self, name: &str) -> String {
        let options = LogsOptionsBuilder::new().stdout(true).stderr(true).tail("40").build();
        let chunks: Vec<_> = self.docker.logs(name, Some(options)).collect().await;
        chunks.into_iter().filter_map(Result::ok).map(|chunk| text(&chunk)).collect()
    }
}

fn container(id: &str) -> String {
    format!("demand-{id}")
}

fn labels(spec: &ServerSpec) -> HashMap<String, String> {
    let mut labels = HashMap::from([(LABEL.to_owned(), spec.id.clone()), (STOP_LABEL.to_owned(), spec.stop.clone())]);
    if let Some(probe) = Probe::of(spec) {
        labels.insert(PLAYERS_LABEL.to_owned(), probe.label());
    }
    labels
}

fn environment(spec: &ServerSpec) -> Vec<String> {
    let mut env: Vec<String> = spec.env.iter().map(|(key, value)| format!("{key}={value}")).collect();
    env.push(format!("STARTUP={}", spec.startup));
    env.sort();
    env
}

fn bytes(mib: u32) -> i64 {
    i64::from(mib) * 1024 * 1024
}

fn text(chunk: &LogOutput) -> String {
    String::from_utf8_lossy(&chunk.clone().into_bytes()).into_owned()
}
