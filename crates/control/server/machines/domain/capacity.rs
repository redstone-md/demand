//! Room on the owner's own machines for servers placed automatically: what the machine has, minus what its
//! servers reserve, minus what the system itself uses.

use demand_protocol::container_memory_mb;

/// Used when a machine has not reported its memory use yet: what a cloud Ubuntu with Docker needs.
pub const DEFAULT_OVERHEAD_MB: u32 = 512;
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
}

impl OwnMachine {
    /// Measures the overhead from the last heartbeat: memory in use minus what running servers reserve.
    /// Without a heartbeat it is the cloud default.
    pub fn measure(
        machine_id: String,
        name: String,
        total_bytes: u64,
        available_bytes: Option<u64>,
        reserved_mb: u32,
        running_mb: u32,
    ) -> Self {
        let overhead_mb = match available_bytes {
            Some(available) => {
                let used_mb = u32::try_from(total_bytes.saturating_sub(available) / MIB).unwrap_or(u32::MAX);
                used_mb.saturating_sub(running_mb).max(MIN_OVERHEAD_MB)
            }
            None => DEFAULT_OVERHEAD_MB,
        };
        let total_mb = u32::try_from(total_bytes / MIB).unwrap_or(u32::MAX);
        Self { machine_id, name, total_mb, overhead_mb, reserved_mb }
    }

    pub fn free_mb(&self) -> u32 {
        self.total_mb.saturating_sub(self.overhead_mb).saturating_sub(self.reserved_mb)
    }
}

/// The machine with the most free memory that fits `memory_mb`; ties go to the lowest id, so the same
/// fleet always gives the same answer.
pub fn least_loaded(machines: &[OwnMachine], memory_mb: u32) -> Option<&OwnMachine> {
    machines
        .iter()
        .filter(|machine| machine.free_mb() >= container_memory_mb(memory_mb))
        .min_by(|a, b| b.free_mb().cmp(&a.free_mb()).then_with(|| a.machine_id.cmp(&b.machine_id)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_one_gigabyte_box_takes_a_small_game_and_the_overhead_comes_from_the_heartbeat() {
        // 1 GiB, 300 MiB in use with nothing running.
        let small = OwnMachine::measure("a".into(), "a".into(), 1024 * MIB, Some(724 * MIB), 0, 0);
        assert_eq!((small.overhead_mb, small.free_mb()), (300, 724));
        let unknown = OwnMachine::measure("b".into(), "b".into(), 1024 * MIB, None, 0, 0);
        assert_eq!(unknown.overhead_mb, DEFAULT_OVERHEAD_MB);
        // An idle game using less than it reserves cannot push the overhead below the floor.
        let idle = OwnMachine::measure("c".into(), "c".into(), 1024 * MIB, Some(824 * MIB), 512, 512);
        assert_eq!(idle.overhead_mb, MIN_OVERHEAD_MB);
    }
}
