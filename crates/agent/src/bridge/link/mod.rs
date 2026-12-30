//! Links between a game machine and a bridge on another machine. The game machine's agent dials out and
//! keeps a few long-lived mutual-TLS connections open to each bridge in front of its servers; the bridge
//! multiplexes every player connection and UDP flow over them as yamux streams. One link carries any
//! number of servers: each stream starts with a header naming its server. See `docs/domains/bridges.md`.

mod exit;
mod host;
mod hub;
mod metered;
mod tls;
pub mod wire;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use tokio::task::AbortHandle;
use tokio_yamux::Config;

pub use exit::STEAM;
pub use host::Links;
pub use hub::{LinkHub, LinkStream};
pub use tls::{Credentials, acceptor, sha256_hex};

/// Links per game machine and bridge when the setting is missing.
pub const DEFAULT_LINKS: usize = 2;
/// More links add no throughput worth their memory on a 1 GB bridge.
pub const MAX_LINKS: usize = 4;
/// A UDP flow with no datagram either way for this long has ended, on both ends.
pub const FLOW_IDLE: Duration = Duration::from_secs(60);
/// A ping this often keeps NAT mappings and idle firewalls open; yamux closes a link whose pings go
/// unanswered for 30 seconds.
const KEEPALIVE: Duration = Duration::from_secs(15);
/// How long a link that is no longer wanted keeps serving the streams it carries.
const DRAIN: Duration = Duration::from_secs(30);
const DRAIN_CHECK: Duration = Duration::from_millis(250);

fn session_config() -> Config {
    Config { keepalive_interval: KEEPALIVE, ..Config::default() }
}

/// Waits until a link's streams end, or `DRAIN` passes, then closes it.
fn drain(streams: Arc<AtomicUsize>, driver: AbortHandle) {
    tokio::spawn(async move {
        let deadline = tokio::time::Instant::now() + DRAIN;
        while streams.load(Ordering::Relaxed) > 0 && tokio::time::Instant::now() < deadline {
            tokio::time::sleep(DRAIN_CHECK).await;
        }
        driver.abort();
    });
}
