//! gRPC messages and service stubs shared by `demand-agent` and the control plane's gateway.
//!
//! The schema is `proto/demand/agent/v1/agent.proto`. The gateway's TLS certificate always names
//! [`GATEWAY_SERVER_NAME`], whatever address the agent dials: the agent trusts only the gateway's own
//! certificate authority, pinned at enrolment.

mod token;

pub use token::JoinToken;

/// Version 1 of the agent protocol.
#[allow(clippy::all, clippy::pedantic)]
pub mod v1 {
    tonic::include_proto!("demand.agent.v1");
}

/// The DNS name in the gateway's server certificate.
pub const GATEWAY_SERVER_NAME: &str = "demand-gateway";

/// The gateway's port when the console does not set one.
pub const DEFAULT_GATEWAY_PORT: u16 = 8443;

/// The DNS name in a bridge's tunnel certificate: game hosts check it, so a tunnel reaches only the bridge
/// control chose, even though every machine's certificate comes from the same authority.
pub fn bridge_server_name(machine_id: &str) -> String {
    format!("{machine_id}.bridge.demand")
}

/// The port bridges accept reverse tunnels on when the console does not set one.
pub const DEFAULT_TUNNEL_PORT: u16 = 8444;

/// How an agent refuses work on a server whose files another job holds; the console waits and asks again.
pub const FILES_BUSY: &str = "another backup, restore or copy of this server is running";

/// The scheme of a download the gateway itself hands out: `demand:<sha512>`.
pub const GATEWAY_FILE: &str = "demand:";

/// The memory limit of a server's container for a server of `memory_mb`. Java eggs size the heap from the
/// server's memory (`-Xmx` or `MaxRAMPercentage`), and the JVM needs room beyond the heap; with no headroom the
/// kernel kills the game as soon as players load chunks. The margins follow Pterodactyl Wings.
pub fn container_memory_mb(memory_mb: u32) -> u32 {
    let share = |percent: u64| u32::try_from(u64::from(memory_mb) * percent / 100).unwrap_or(u32::MAX);
    // A smaller share above a tier never gives less headroom than the tier's top, so a larger server always
    // gets the larger limit.
    let headroom = match memory_mb {
        0..=2048 => share(15),
        2049..=4096 => share(10).max(307),
        _ => share(5).max(409),
    };
    memory_mb.saturating_add(headroom)
}

/// What an agent reports when a copy between two machines broke off with the connection, so control knows that
/// trying again goes on where it was.
pub const TRANSFER_LOST: &str = "the connection between the machines was lost";

/// The kernel's random id of its current boot, the same in every container of a machine: two programs that read
/// the same one run on the same machine.
pub fn boot_id() -> Option<String> {
    let id = std::fs::read_to_string("/proc/sys/kernel/random/boot_id").ok()?;
    Some(id.trim().to_owned()).filter(|id| !id.is_empty())
}

#[cfg(test)]
mod tests {
    use super::container_memory_mb;

    #[test]
    fn small_servers_get_the_widest_margin() {
        assert_eq!(container_memory_mb(1024), 1177);
        assert_eq!(container_memory_mb(4096), 4505);
        assert_eq!(container_memory_mb(8192), 8601);
    }

    #[test]
    fn a_larger_server_never_gets_a_smaller_limit() {
        assert!(container_memory_mb(2049) > container_memory_mb(2048));
        assert!(container_memory_mb(4097) > container_memory_mb(4096));
    }
}
