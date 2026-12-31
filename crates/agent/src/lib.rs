//! The parts of `demand-agent` that run apart from the gateway session and are tested on their own.

pub mod backup;
pub mod bridge;
pub mod disks;
pub mod names;
pub mod preemption;
pub mod transfer;

/// Writes one line to the agent's log, standard error, which systemd keeps.
pub fn log(message: &str) {
    eprintln!("demand-agent: {message}");
}
