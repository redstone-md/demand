//! Crash reports on their way from the gateway to the module that keeps them, and what an agent can do.

use std::sync::Arc;

use demand_protocol::v1::{Feature, ServerCrash};

use super::MachineService;

/// Told about every crash an agent reports, repeats included. Called from the gateway's session tasks, so an
/// implementation must return quickly.
pub trait CrashObserver: Send + Sync {
    fn crashed(&self, machine_id: &str, crash: ServerCrash);
}

impl MachineService {
    /// Lets another module keep crash reports; set once.
    pub fn set_crash_observer(&self, observer: Arc<dyn CrashObserver>) {
        let _ = self.crash_observer.set(observer);
    }

    /// The agent of machine `id` reported a crash.
    pub fn crash_reported(&self, id: &str, crash: ServerCrash) {
        if let Some(observer) = self.crash_observer.get() {
            observer.crashed(id, crash);
        }
    }

    /// Whether the connected agent of machine `id` is too old for `feature`; false while it is offline, since
    /// nothing is known then.
    pub fn lacks(&self, id: &str, feature: Feature) -> bool {
        self.live.features(id).is_some_and(|features| !features.contains(&feature.into()))
    }

    /// Whether machine `id` is connected and its agent has `feature`.
    pub fn has(&self, id: &str, feature: Feature) -> bool {
        self.live.features(id).is_some_and(|features| features.contains(&feature.into()))
    }
}
