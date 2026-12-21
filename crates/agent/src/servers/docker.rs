//! The Docker runtime: the host's daemon, through its socket, as on Unraid, TrueNAS and CasaOS.
//!
//! Containers are named `demand-<server id>` and labelled with the id, so the agent finds them again after
//! a restart. The data directory is bind-mounted where Pterodactyl images expect it.

use std::collections::HashMap;
use std::net::IpAddr;
use std::path::Path;

use anyhow::{Context, Result};
use bollard::Docker;
use bollard::container::LogOutput;
use bollard::errors::Error as DockerError;
use bollard::models::{ContainerCreateBody, ContainerSummaryStateEnum, HostConfig, PortBinding};
use bollard::query_parameters::{
    AttachContainerOptionsBuilder, CreateContainerOptionsBuilder, CreateImageOptionsBuilder, InspectContainerOptions,
    KillContainerOptionsBuilder, ListContainersOptionsBuilder, LogsOptionsBuilder, RemoveContainerOptionsBuilder,
};
use demand_protocol::container_memory_mb;
use demand_protocol::v1::{Installer, ServerSpec};
use futures_util::{Stream, StreamExt};
use tokio::io::AsyncWriteExt;

use super::players::Probe;

/// The user Pterodactyl images run as; the data directory belongs to it.
pub const CONTAINER_USER: u32 = 988;
const LABEL: &str = "demand.server";
/// The egg's stop command, kept on the container so a restarted agent stops an adopted server the same way.
const STOP_LABEL: &str = "demand.stop";
/// How the agent counts the server's players, for the same reason.
const PLAYERS_LABEL: &str = "demand.players";
/// Wings' default; enough for JVM threads, not for a fork bomb.
const PIDS_LIMIT: i64 = 512;

pub struct DockerRuntime {
    docker: Docker,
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

/// What the daemon knows about an ended container beyond its exit code.
#[derive(Debug, Default)]
pub struct Ending {
    pub oom_killed: bool,
    pub uptime_seconds: u64,
}

impl DockerRuntime {
    /// Connects to the local daemon; `None` when there is none.
    pub async fn connect() -> Option<Self> {
        let docker = Docker::connect_with_socket_defaults().ok()?;
        docker.ping().await.ok()?;
        Some(Self { docker })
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

    /// Creates and starts the server's container, replacing an old one of the same server.
    pub async fn start(&self, spec: &ServerSpec, data: &Path) -> Result<()> {
        self.pull(&spec.image).await?;
        let name = container(&spec.id);
        self.remove(&name).await?;
        let ports = [format!("{}/tcp", spec.port), format!("{}/udp", spec.port)];
        let binding =
            || Some(vec![PortBinding { host_ip: Some("0.0.0.0".into()), host_port: Some(spec.port.to_string()) }]);
        let body = ContainerCreateBody {
            image: Some(spec.image.clone()),
            user: Some(format!("{CONTAINER_USER}:{CONTAINER_USER}")),
            env: Some(environment(spec)),
            labels: Some(labels(spec)),
            exposed_ports: Some(ports.to_vec()),
            tty: Some(true),
            open_stdin: Some(true),
            attach_stdin: Some(true),
            host_config: Some(HostConfig {
                binds: Some(vec![format!("{}:/home/container", data.display())]),
                memory: Some(bytes(container_memory_mb(spec.memory_mb))),
                memory_swap: Some(bytes(container_memory_mb(spec.memory_mb))),
                pids_limit: Some(PIDS_LIMIT),
                port_bindings: Some(ports.iter().map(|port| (port.clone(), binding())).collect()),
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

    /// The server container's own address on Docker's network, where the host reaches every port the game
    /// opened, published or not.
    pub async fn address(&self, id: &str) -> Result<IpAddr> {
        let options = None::<bollard::query_parameters::InspectContainerOptions>;
        let found =
            self.docker.inspect_container(&container(id), options).await.context("cannot inspect the server")?;
        let networks = found.network_settings.and_then(|settings| settings.networks).unwrap_or_default();
        networks
            .into_values()
            .filter_map(|network| network.ip_address?.parse().ok())
            .next()
            .context("the server's container has no address")
    }

    /// Waits for the server's container to exit.
    pub async fn exited(&self, id: &str) -> Result<Exit> {
        self.wait(&container(id)).await
    }

    /// How the server's ended container is recorded, read before `discard` deletes it.
    pub async fn ending(&self, id: &str) -> Ending {
        let inspected = self.docker.inspect_container(&container(id), None::<InspectContainerOptions>).await;
        let Some(state) = inspected.ok().and_then(|inspected| inspected.state) else { return Ending::default() };
        Ending {
            oom_killed: state.oom_killed.unwrap_or_default(),
            uptime_seconds: uptime(state.started_at.as_deref(), state.finished_at.as_deref()),
        }
    }

    /// Writes a line to the server's console.
    pub async fn send(&self, id: &str, line: &str) -> Result<()> {
        let options = AttachContainerOptionsBuilder::new().stdin(true).stream(true).build();
        let mut attached =
            self.docker.attach_container(&container(id), Some(options)).await.context("cannot attach")?;
        attached.input.write_all(format!("{line}\n").as_bytes()).await?;
        attached.input.flush().await?;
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

/// Seconds between two of the daemon's RFC 3339 times.
fn uptime(started: Option<&str>, finished: Option<&str>) -> u64 {
    let time = |text: Option<&str>| text?.parse::<rustic_core::jiff::Timestamp>().ok();
    match (time(started), time(finished)) {
        (Some(started), Some(finished)) => (finished.as_second() - started.as_second()).max(0) as u64,
        _ => 0,
    }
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
