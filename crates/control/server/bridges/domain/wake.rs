//! How often a bridge may start a server: a player who keeps clicking Join, or anyone scanning the port,
//! must not turn into a start storm or a pile of cloud boots.

use std::collections::HashMap;
use std::sync::Mutex;

/// One start per server in this span, in Unix milliseconds.
const SPACING_MS: i64 = 60_000;

#[derive(Default)]
pub struct WakeLimiter {
    last: Mutex<HashMap<String, i64>>,
}

impl WakeLimiter {
    /// Whether the server may start at `now`; a yes is remembered, so the next minute says no.
    pub fn allow(&self, server_id: &str, now: i64) -> bool {
        let mut last = self.last.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        last.retain(|_, at| now - *at < SPACING_MS);
        if last.contains_key(server_id) {
            return false;
        }
        last.insert(server_id.to_owned(), now);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_server_starts_at_most_once_a_minute() {
        let limiter = WakeLimiter::default();
        assert!(limiter.allow("a", 1_000));
        assert!(!limiter.allow("a", 1_000 + SPACING_MS - 1));
        assert!(limiter.allow("b", 1_000), "other servers are limited on their own");
        assert!(limiter.allow("a", 1_000 + SPACING_MS));
    }
}
