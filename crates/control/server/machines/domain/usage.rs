//! What one running server uses.

use voltrs::prelude::*;

/// One measurement. Rates are averages since the one before.
#[model]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UsagePoint {
    /// Unix milliseconds when it arrived.
    pub at: i64,
    /// CPUs kept busy: 1.5 is one and a half of them.
    pub cpus: f32,
    pub memory_bytes: u64,
    /// Bytes per second.
    pub received: u64,
    pub sent: u64,
    /// Bytes per second; `None` where the machine does not count disk traffic by server.
    pub read: Option<u64>,
    pub written: Option<u64>,
}

/// The newest measurements of a server, oldest first, with what they are measured against.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ServerUsage {
    pub points: Vec<UsagePoint>,
    /// The first of `points` does not follow what the caller has.
    pub reset: bool,
    pub memory_limit_bytes: Option<u64>,
    /// The size of the server's files.
    pub disk_bytes: Option<u64>,
}
