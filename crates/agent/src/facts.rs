//! What the agent tells the gateway about this machine.

use std::path::Path;

use anyhow::Context;

use demand_protocol::v1::{Facts, Heartbeat, Runtime};
use sysinfo::{CpuRefreshKind, Disks, MemoryRefreshKind, RefreshKind, System};

use crate::processes;

const DOCKER_SOCKET: &str = "/var/run/docker.sock";
const CGROUP_V2: &str = "/sys/fs/cgroup/cgroup.controllers";

/// Reads memory, load and the disk that holds `data_dir`.
pub struct Probe {
    system: System,
    disks: Disks,
    data_dir: std::path::PathBuf,
}

impl Probe {
    pub fn new(data_dir: &Path) -> anyhow::Result<Self> {
        let refresh = RefreshKind::nothing()
            .with_memory(MemoryRefreshKind::nothing().with_ram())
            .with_cpu(CpuRefreshKind::nothing().with_usage());
        let mut system = System::new_with_specifics(refresh)?;
        // CPU shares are measured between two refreshes; this first one starts the interval.
        processes::busiest(&mut system, cpus(), 1);
        let disks = Disks::new_with_refreshed_list()?;
        // Mount points are absolute, so a relative or symlinked directory would match no disk.
        let data_dir = std::fs::canonicalize(data_dir)
            .with_context(|| format!("the data directory {} does not exist", data_dir.display()))?;
        Ok(Self { system, disks, data_dir })
    }

    pub fn facts(&self) -> Facts {
        let mut facts = Facts {
            hostname: System::host_name().unwrap_or_default(),
            os: System::long_os_version().unwrap_or_default(),
            kernel: System::kernel_version().unwrap_or_default(),
            arch: std::env::consts::ARCH.to_owned(),
            cpus: cpus(),
            memory_bytes: self.system.total_memory(),
            disk_bytes: self.disk().map(|disk| disk.total_space()).unwrap_or_default(),
            runtime: 0,
            distribution: System::distribution_id(),
            boot_time: System::boot_time().unwrap_or_default(),
        };
        facts.set_runtime(runtime());
        facts
    }

    pub fn heartbeat(&mut self) -> Heartbeat {
        self.system.refresh_memory_specifics(MemoryRefreshKind::nothing().with_ram());
        self.system.refresh_cpu_usage();
        self.disks.refresh(true);
        let memory_total = self.system.total_memory();
        let processes = processes::busiest(&mut self.system, cpus(), memory_total);
        Heartbeat {
            memory_available_bytes: self.system.available_memory(),
            disk_available_bytes: self.disk().map(|disk| disk.available_space()).unwrap_or_default(),
            load: System::load_average().map_or(0.0, |load| (load.one / f64::from(cpus())) as f32),
            cpu: self.system.global_cpu_usage() / 100.0,
            processes,
        }
    }

    /// The disk mounted at the longest prefix of the data directory.
    fn disk(&self) -> Option<&sysinfo::Disk> {
        self.disks
            .iter()
            .filter(|disk| self.data_dir.starts_with(disk.mount_point()))
            .max_by_key(|disk| disk.mount_point().as_os_str().len())
    }
}

/// Docker when its socket is reachable (NAS platforms), otherwise the built-in runtime on cgroups v2.
fn runtime() -> Runtime {
    if Path::new(DOCKER_SOCKET).exists() {
        Runtime::Docker
    } else if Path::new(CGROUP_V2).exists() {
        Runtime::Builtin
    } else {
        Runtime::Unspecified
    }
}

fn cpus() -> u32 {
    std::thread::available_parallelism().map_or(1, |count| u32::try_from(count.get()).unwrap_or(u32::MAX))
}
