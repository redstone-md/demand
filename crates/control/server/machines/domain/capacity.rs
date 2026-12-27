//! Room on the owner's own machines for servers placed automatically: what the machine has, minus what its
//! servers reserve, minus what the system itself uses.

use demand_protocol::container_memory_mb;

use super::MachineRuntime;

/// Used when a machine has not reported its memory use yet: what a cloud Ubuntu with Docker needs.
pub const DEFAULT_OVERHEAD_MB: u32 = 512;
/// The same with Podman. It was measured to take some 40 MiB less than Docker on Ubuntu 24.04 with 1 GB.
const PODMAN_OVERHEAD_MB: u32 = 448;
/// The least a system is assumed to use, so a reading taken while a game is idle cannot make room appear.
pub const MIN_OVERHEAD_MB: u32 = 192;
const MIB: u64 = 1024 * 1024;

/// An own machine that may take automatic servers, with its memory in MiB.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwnMachine {
    pub machine_id: String,
    pub name: String,
    pub total_mb: u32,
    /// What the system, Docker, the agent, and on a panel host the panel itself, use beside the games.
    pub overhead_mb: u32,
    /// The memory of every server placed on the machine, running or not: each may start at any time.
    pub reserved_mb: u32,
    /// The part of `reserved_mb` in use now: servers that run or are being started.
    pub active_mb: u32,
}

impl OwnMachine {
    /// Measures the overhead from the last heartbeat: memory in use minus what running servers reserve.
    /// Without a heartbeat it is what `runtime` is counted with.
    pub fn measure(
        machine_id: String,
        name: String,
        total_bytes: u64,
        available_bytes: Option<u64>,
        runtime: MachineRuntime,
        load: Load,
    ) -> Self {
        let overhead_mb = match available_bytes {
            Some(available) => {
                let used_mb = u32::try_from(total_bytes.saturating_sub(available) / MIB).unwrap_or(u32::MAX);
                used_mb.saturating_sub(load.running_mb).max(MIN_OVERHEAD_MB)
            }
            None => system_mb(runtime),
        };
        let total_mb = u32::try_from(total_bytes / MIB).unwrap_or(u32::MAX);
        Self { machine_id, name, total_mb, overhead_mb, reserved_mb: load.reserved_mb, active_mb: load.active_mb }
    }

    /// What is left with every server placed there running.
    pub fn free_mb(&self) -> u32 {
        self.total_mb.saturating_sub(self.overhead_mb).saturating_sub(self.reserved_mb)
    }

    /// What is left beside the servers that run now.
    pub fn free_now_mb(&self) -> u32 {
        self.total_mb.saturating_sub(self.overhead_mb).saturating_sub(self.active_mb)
    }
}

/// What the servers placed on a machine take, in MiB; container limits except for `running_mb`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Load {
    /// Every server.
    pub reserved_mb: u32,
    /// Those that run or are being started.
    pub active_mb: u32,
    /// The memory setting of those that run. What a game uses of its headroom counts as overhead, which errs
    /// on the safe side.
    pub running_mb: u32,
}

/// What the system is counted to use on a machine that runs its containers with `runtime`.
pub fn system_mb(runtime: MachineRuntime) -> u32 {
    if runtime == MachineRuntime::Podman { PODMAN_OVERHEAD_MB } else { DEFAULT_OVERHEAD_MB }
}

/// What a machine has for its servers once the system took its part. The last heartbeat is left out: right after
/// a stop it still counts the game that stopped.
pub fn usable_mb(total_mb: u32, runtime: MachineRuntime) -> u32 {
    total_mb.saturating_sub(system_mb(runtime))
}

/// Whether a server can start where it already is, with `usable_mb` for games, beside others whose limits take
/// `active_mb`. Alone it always can.
pub fn stays(usable_mb: u32, active_mb: u32, memory_mb: u32) -> bool {
    active_mb == 0 || usable_mb.saturating_sub(active_mb) >= container_memory_mb(memory_mb)
}

/// The machine for a server of `memory_mb`: one with room beside every server placed there, else one with
/// room beside those that run now.
pub fn best(machines: &[OwnMachine], memory_mb: u32) -> Option<&OwnMachine> {
    most_free(machines, memory_mb, OwnMachine::free_mb)
        .or_else(|| most_free(machines, memory_mb, OwnMachine::free_now_mb))
}

/// The machine with the most free memory that fits `memory_mb`; ties go to the lowest id, so the same
/// fleet always gives the same answer.
fn most_free(machines: &[OwnMachine], memory_mb: u32, free: fn(&OwnMachine) -> u32) -> Option<&OwnMachine> {
    machines
        .iter()
        .filter(|machine| free(machine) >= container_memory_mb(memory_mb))
        .min_by(|a, b| free(b).cmp(&free(a)).then_with(|| a.machine_id.cmp(&b.machine_id)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_one_gigabyte_box_takes_a_small_game_and_the_overhead_comes_from_the_heartbeat() {
        // 1 GiB, 300 MiB in use with nothing running.
        let small = OwnMachine::measure(
            "a".into(),
            "a".into(),
            1024 * MIB,
            Some(724 * MIB),
            MachineRuntime::Docker,
            Load::default(),
        );
        assert_eq!((small.overhead_mb, small.free_mb()), (300, 724));
        let unknown =
            OwnMachine::measure("b".into(), "b".into(), 1024 * MIB, None, MachineRuntime::Podman, Load::default());
        assert_eq!(unknown.overhead_mb, PODMAN_OVERHEAD_MB);
        // An idle game using less than it reserves cannot push the overhead below the floor.
        let load = Load { reserved_mb: 512, active_mb: 512, running_mb: 512 };
        let idle =
            OwnMachine::measure("c".into(), "c".into(), 1024 * MIB, Some(824 * MIB), MachineRuntime::Docker, load);
        assert_eq!(idle.overhead_mb, MIN_OVERHEAD_MB);
    }

    #[test]
    fn a_server_stays_where_it_is_unless_others_running_there_leave_no_room() {
        assert!(stays(7680, 0, 8192), "alone it always starts, even with a tight limit");
        assert!(stays(7680, 2048, 4096));
        assert!(!stays(7680, 4096, 4096));
    }
}
