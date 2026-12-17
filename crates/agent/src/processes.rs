//! Which programs keep the machine busy: processes grouped by name, the busiest first.

use std::collections::HashMap;

use demand_protocol::v1::ProcessUsage;
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System};

/// How many programs a heartbeat names.
const TOP: usize = 8;

/// Refreshes CPU and memory of every process and returns the busiest programs. CPU shares are
/// measured since the previous call, so the first call reports none.
pub fn busiest(system: &mut System, memory_total: u64) -> Vec<ProcessUsage> {
    let refresh = ProcessRefreshKind::nothing().with_cpu().with_memory().without_tasks();
    system.refresh_processes_specifics(ProcessesToUpdate::All, true, refresh);
    // The host's CPUs, not the agent's own allowance, so a share reads against the whole machine.
    let cpus = system.cpus().len().max(1) as f32;
    let mut programs: HashMap<String, ProcessUsage> = HashMap::new();
    // Kernel threads have no memory of their own and are not programs a person can act on.
    for process in system.processes().values().filter(|process| process.memory() > 0) {
        let name = process.name().to_string_lossy().into_owned();
        let entry = programs.entry(name.clone()).or_insert_with(|| ProcessUsage { name, ..ProcessUsage::default() });
        entry.cpu += process.cpu_usage() / 100.0 / cpus;
        entry.memory_bytes += process.memory();
        entry.count += 1;
    }
    let weight = |usage: &ProcessUsage| usage.cpu.max(usage.memory_bytes as f32 / memory_total.max(1) as f32);
    let mut programs: Vec<ProcessUsage> = programs.into_values().collect();
    programs.sort_by(|a, b| weight(b).total_cmp(&weight(a)));
    programs.truncate(TOP);
    programs
}
