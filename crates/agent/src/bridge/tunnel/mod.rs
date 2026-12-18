//! Reverse tunnels for game hosts behind NAT: the host dials out to the bridge over mutual TLS and the
//! bridge multiplexes player connections over that one connection with yamux.

mod host;
mod hub;
mod tls;

pub use host::{Tunnels, serve as serve_tunnel};
pub use hub::TunnelHub;
pub use tls::{Credentials, acceptor, sha256_hex};
