//! What a server's container has used so far, as the engine counts it.

use anyhow::{Context, Result};
use bollard::models::{ContainerBlkioStats, ContainerMemoryStats, ContainerStatsResponse};
use bollard::query_parameters::StatsOptionsBuilder;
use futures_util::StreamExt;

use super::{DockerRuntime, container};

/// Totals since the container started, and the memory it holds now.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Counters {
    pub cpu_nanoseconds: u64,
    pub memory_bytes: u64,
    pub memory_limit_bytes: u64,
    pub received: u64,
    pub sent: u64,
    /// Bytes read from disk and written to it; `None` where the kernel does not count them.
    pub disk: Option<(u64, u64)>,
}

impl DockerRuntime {
    pub async fn counters(&self, id: &str) -> Result<Counters> {
        // One shot: otherwise Docker waits a second to compare two samples of its own.
        let options = StatsOptionsBuilder::new().stream(false).one_shot(true).build();
        let mut stats = self.docker.stats(&container(id), Some(options));
        let found = stats.next().await.context("no statistics")?.context("cannot read the server's statistics")?;
        Ok(found.into())
    }
}

impl From<ContainerStatsResponse> for Counters {
    fn from(found: ContainerStatsResponse) -> Self {
        let memory = found.memory_stats.unwrap_or_default();
        let networks = found.networks.unwrap_or_default();
        let total = |pick: fn(&bollard::models::ContainerNetworkStats) -> Option<u64>| {
            networks.values().filter_map(pick).fold(0, u64::saturating_add)
        };
        Self {
            cpu_nanoseconds: found.cpu_stats.and_then(|cpu| cpu.cpu_usage?.total_usage).unwrap_or_default(),
            memory_bytes: held(&memory),
            memory_limit_bytes: memory.limit.unwrap_or_default(),
            received: total(|network| network.rx_bytes),
            sent: total(|network| network.tx_bytes),
            disk: found.blkio_stats.as_ref().and_then(disk),
        }
    }
}

/// Memory without the cache of files not used lately, as `docker stats` shows it. The key differs between the two
/// versions of cgroups; Podman sends none, because its figure is already without the cache.
fn held(memory: &ContainerMemoryStats) -> u64 {
    let stats = memory.stats.as_ref();
    let cache = stats.and_then(|stats| stats.get("total_inactive_file").or_else(|| stats.get("inactive_file")));
    memory.usage.unwrap_or_default().saturating_sub(cache.copied().unwrap_or_default())
}

/// Docker writes the operations in lower case and Podman capitalised. A game reads its files as it starts, so no
/// entry at all means that nobody counts.
fn disk(stats: &ContainerBlkioStats) -> Option<(u64, u64)> {
    let entries = stats.io_service_bytes_recursive.as_ref().filter(|entries| !entries.is_empty())?;
    let total = |wanted: &str| {
        let of = entries.iter().filter(|entry| entry.op.as_ref().is_some_and(|op| op.eq_ignore_ascii_case(wanted)));
        of.filter_map(|entry| entry.value).fold(0, u64::saturating_add)
    };
    Some((total("read"), total("write")))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn counters(json: &str) -> Counters {
        serde_json::from_str::<ContainerStatsResponse>(json).unwrap().into()
    }

    #[test]
    fn reads_what_docker_and_podman_send() {
        let docker = counters(
            r#"{"cpu_stats": {"cpu_usage": {"total_usage": 7}},
                "memory_stats": {"usage": 100, "limit": 500, "stats": {"inactive_file": 40}},
                "networks": {"eth0": {"rx_bytes": 1, "tx_bytes": 2}, "eth1": {"rx_bytes": 10, "tx_bytes": 20}},
                "blkio_stats": {"io_service_bytes_recursive":
                    [{"op": "read", "value": 3}, {"op": "write", "value": 4}, {"op": "write", "value": 5}]}}"#,
        );
        let expected = Counters {
            cpu_nanoseconds: 7,
            memory_bytes: 60,
            memory_limit_bytes: 500,
            received: 11,
            sent: 22,
            disk: Some((3, 9)),
        };
        assert_eq!(docker, expected);
        let podman = counters(
            r#"{"memory_stats": {"usage": 100, "limit": 500},
                "blkio_stats": {"io_service_bytes_recursive": [{"op": "Read", "value": 3}]}}"#,
        );
        assert_eq!((podman.memory_bytes, podman.disk), (100, Some((3, 0))));
        assert_eq!(counters(r#"{"blkio_stats": {"io_service_bytes_recursive": []}}"#).disk, None);
    }
}
