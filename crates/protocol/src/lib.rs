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
