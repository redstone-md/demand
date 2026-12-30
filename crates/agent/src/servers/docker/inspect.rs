//! What Docker records about a server's container.

use std::net::IpAddr;

use anyhow::{Context, Result};
use bollard::models::ContainerInspectResponse;
use bollard::query_parameters::InspectContainerOptions;

use super::{DockerRuntime, container};

/// What the daemon knows about an ended container beyond its exit code.
#[derive(Debug, Default)]
pub struct Ending {
    pub oom_killed: bool,
    pub uptime_seconds: u64,
}

impl DockerRuntime {
    /// The server container's own address on Docker's network, where the host reaches every port the game
    /// opened, published or not.
    pub async fn address(&self, id: &str) -> Result<IpAddr> {
        let found = self.inspect(id).await?;
        let networks = found.network_settings.and_then(|settings| settings.networks).unwrap_or_default();
        networks
            .into_values()
            .filter_map(|network| network.ip_address?.parse().ok())
            .next()
            .context("the server's container has no address")
    }

    /// The value of `name` in the environment the server's container was created with.
    pub async fn variable(&self, id: &str, name: &str) -> Result<Option<String>> {
        let found = self.inspect(id).await?;
        let env = found.config.and_then(|config| config.env).unwrap_or_default();
        Ok(env.iter().find_map(|pair| pair.strip_prefix(name)?.strip_prefix('=')).map(str::to_owned))
    }

    /// The first process of the server's running container, as this machine numbers it.
    pub async fn process(&self, id: &str) -> Result<i64> {
        let state = self.inspect(id).await?.state;
        state.and_then(|state| state.pid).filter(|pid| *pid > 0).context("the server's container does not run")
    }

    /// How the server's ended container is recorded, read before `discard` deletes it.
    pub async fn ending(&self, id: &str) -> Ending {
        let Some(state) = self.inspect(id).await.ok().and_then(|inspected| inspected.state) else {
            return Ending::default();
        };
        Ending {
            oom_killed: state.oom_killed.unwrap_or_default(),
            uptime_seconds: uptime(state.started_at.as_deref(), state.finished_at.as_deref()),
        }
    }

    async fn inspect(&self, id: &str) -> Result<ContainerInspectResponse> {
        let options = None::<InspectContainerOptions>;
        self.docker.inspect_container(&container(id), options).await.context("cannot inspect the server")
    }
}

/// Seconds between two of the daemon's RFC 3339 times.
fn uptime(started: Option<&str>, finished: Option<&str>) -> u64 {
    let time = |text: Option<&str>| text?.parse::<rustic_core::jiff::Timestamp>().ok();
    match (time(started), time(finished)) {
        (Some(started), Some(finished)) => (finished.as_second() - started.as_second()).max(0) as u64,
        _ => 0,
    }
}
