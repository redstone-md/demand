//! Which program runs the containers: Docker or Podman, whose service answers the same requests.

use std::path::Path;
use std::time::Duration;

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

    /// Podman's service names itself and its version among the components.
    async fn of(docker: &Docker) -> Option<Self> {
        let version = docker.version().await.ok()?;
        let components = version.components.unwrap_or_default();
        let Some(podman) = components.iter().find(|component| component.name == "Podman Engine") else {
            return Some(Self::Docker);
        };
        let mut parts = podman.version.split('.').map_while(|part| part.parse::<u32>().ok());
        let version = (parts.next().unwrap_or(u32::MAX), parts.next().unwrap_or(0));
        if version < OLDEST_PODMAN {
            let (major, minor) = OLDEST_PODMAN;
            log(&format!("Podman {} is too old; version {major}.{minor} or newer is needed", podman.version));
            return None;
        }
        Some(Self::Podman)
    }
}

impl DockerRuntime {
    /// Connects to the engine the owner chose. Without a choice that is Docker, or else Podman, and on a machine
    /// with both the one that already runs servers: the other would start them a second time on the same files.
    /// `None` when none answers.
    pub async fn connect(chosen: Option<Engine>) -> Option<Self> {
        for _ in 0..TRIES {
            let mut found = Vec::new();
            for docker in [
                Docker::connect_with_socket_defaults().ok(),
                Docker::connect_with_unix(PODMAN_SOCKET, TIMEOUT, API_DEFAULT_VERSION).ok(),
            ]
            .into_iter()
            .flatten()
            {
                if let Some(engine) = Engine::of(&docker).await.filter(|engine| chosen.is_none_or(|it| it == *engine)) {
                    let runtime = Self { docker, engine };
                    let servers = runtime.running().await.map_or(0, |servers| servers.len());
                    found.push((runtime, servers));
                }
            }
            if let Some(index) = preferred(&found.iter().map(|(_, servers)| *servers).collect::<Vec<_>>()) {
                return Some(found.swap_remove(index).0);
            }
            // A chosen engine is there, so its socket may only be late.
            if chosen.is_none() && ![DOCKER_SOCKET, PODMAN_SOCKET].iter().any(|socket| Path::new(socket).exists()) {
                return None;
            }
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
        None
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
