//! Which program runs the containers: Docker or Podman, whose service answers the same requests.

use std::path::Path;
use std::time::Duration;

use anyhow::Result;
use bollard::{API_DEFAULT_VERSION, Docker};
use demand_protocol::v1::Runtime;

use super::DockerRuntime;
use demand_agent::log;

const DOCKER_SOCKET: &str = "/var/run/docker.sock";
/// systemd listens here and starts Podman's service for as long as someone is connected.
const PODMAN_SOCKET: &str = "/run/podman/podman.sock";
/// Seconds a request may take; `bollard`'s own default.
const TIMEOUT: u64 = 120;
/// The oldest one tested, of Ubuntu 22.04.
const OLDEST_PODMAN: (u32, u32) = (3, 4);
/// At boot the agent can be up before the service behind a socket is.
const TRIES: u32 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum Engine {
    Docker,
    Podman,
}

impl Engine {
    pub fn runtime(self) -> Runtime {
        match self {
            Self::Docker => Runtime::Docker,
            Self::Podman => Runtime::Podman,
        }
    }

    /// Podman's service names itself and its version among the components. An error when nothing answers, `None`
    /// for a Podman that is too old.
    async fn of(docker: &Docker) -> Result<Option<Self>> {
        let components = docker.version().await?.components.unwrap_or_default();
        let Some(podman) = components.iter().find(|component| component.name == "Podman Engine") else {
            return Ok(Some(Self::Docker));
        };
        let mut parts = podman.version.split('.').map_while(|part| part.parse::<u32>().ok());
        let version = (parts.next().unwrap_or(u32::MAX), parts.next().unwrap_or(0));
        if version < OLDEST_PODMAN {
            let (major, minor) = OLDEST_PODMAN;
            log(&format!("Podman {} is too old; version {major}.{minor} or newer is needed", podman.version));
            return Ok(None);
        }
        Ok(Some(Self::Podman))
    }
}

impl DockerRuntime {
    /// Connects to the engine the owner chose. Without a choice that is Docker, or else Podman, and on a machine
    /// with both the one that already runs servers: the other would start them a second time on the same files.
    /// So one that is there but does not answer is waited for, as long as `TRIES` allows. `None` when none answers.
    pub async fn connect(chosen: Option<Engine>) -> Option<Self> {
        for left in (0..TRIES).rev() {
            let (mut found, mut late) = (Vec::new(), false);
            for (engine, socket) in [(Engine::Docker, DOCKER_SOCKET), (Engine::Podman, PODMAN_SOCKET)] {
                if chosen.is_some_and(|chosen| chosen != engine) {
                    continue;
                }
                if !Path::new(socket).exists() {
                    // A chosen engine is installed, so its socket is only late.
                    late |= chosen.is_some();
                    continue;
                }
                match Self::probe(socket, chosen).await {
                    Ok(probed) => found.extend(probed),
                    Err(_) => late = true,
                }
            }
            if !late || left == 0 {
                let index = preferred(&found.iter().map(|(_, servers)| *servers).collect::<Vec<_>>())?;
                return Some(found.swap_remove(index).0);
            }
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
        None
    }

    /// The engine behind a socket and how many servers it runs; `None` for one that cannot be used.
    async fn probe(socket: &str, chosen: Option<Engine>) -> Result<Option<(Self, usize)>> {
        // Without this an engine older than the client refuses every request.
        let docker = Docker::connect_with_unix(socket, TIMEOUT, API_DEFAULT_VERSION)?.negotiate_version().await?;
        let Some(engine) = Engine::of(&docker).await?.filter(|engine| chosen.is_none_or(|chosen| chosen == *engine))
        else {
            return Ok(None);
        };
        let runtime = Self { docker, engine };
        let servers = runtime.running().await?.len();
        Ok(Some((runtime, servers)))
    }
}

/// The first engine, unless only a later one has servers running.
fn preferred(running: &[usize]) -> Option<usize> {
    running.iter().position(|servers| *servers > 0).or(if running.is_empty() { None } else { Some(0) })
}

#[cfg(test)]
mod tests {
    use super::preferred;

    #[test]
    fn docker_comes_first_unless_only_podman_has_servers() {
        assert_eq!(preferred(&[]), None);
        assert_eq!(preferred(&[0, 0]), Some(0));
        assert_eq!(preferred(&[0, 2]), Some(1));
        assert_eq!(preferred(&[1, 2]), Some(0));
    }
}
