//! What a knock may do, and how often: a player who keeps clicking Join, or anyone scanning the port, must
//! not turn into a start storm, a pile of cloud boots, or a machine the owner did not allow.

use std::collections::HashMap;
use std::sync::Mutex;

/// One start per server in this span, in Unix milliseconds.
const SPACING_MS: i64 = 60_000;

/// What a knock on a sleeping server does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Knock {
    /// Start it on the owner's machines, or on the cloud machine it has.
    Start,
    /// Place it and create its machine first: the owner turned that on for the bridge.
    CreateMachine,
    /// It needs a new cloud machine and the bridge may not create one.
    Refuse,
}

/// The knock's outcome for a server that `needs_cloud`, behind a bridge whose owner did or did not
/// allow it to create machines. Creating one spends money, so it is never the default.
pub fn knock(needs_cloud: bool, create_machine: bool) -> Knock {
    match (needs_cloud, create_machine) {
        (false, _) => Knock::Start,
        (true, true) => Knock::CreateMachine,
        (true, false) => Knock::Refuse,
    }
}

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

    /// Milliseconds until the server may start again.
    pub fn wait(&self, server_id: &str, now: i64) -> i64 {
        let last = self.last.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        last.get(server_id).map_or(0, |at| (at + SPACING_MS - now).max(0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_knock_creates_a_machine_only_when_the_bridge_allows_it() {
        assert_eq!(knock(true, true), Knock::CreateMachine);
        assert_eq!(knock(true, false), Knock::Refuse, "off by default: a knock never spends money unasked");
        assert_eq!(knock(false, false), Knock::Start, "a server with a machine starts as before");
        assert_eq!(knock(false, true), Knock::Start);
    }

    #[test]
    fn a_server_starts_at_most_once_a_minute() {
        let limiter = WakeLimiter::default();
        assert!(limiter.allow("a", 1_000));
        assert!(!limiter.allow("a", 1_000 + SPACING_MS - 1));
        assert_eq!(limiter.wait("a", 11_000), SPACING_MS - 10_000);
        assert!(limiter.allow("b", 1_000), "other servers are limited on their own");
        assert!(limiter.allow("a", 1_000 + SPACING_MS));
    }
}
