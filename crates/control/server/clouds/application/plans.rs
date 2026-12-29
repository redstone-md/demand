//! Machine types an account's plan refused, such as the larger ones on the AWS free plan. The cloud tells only
//! when asked to create one, so they are remembered and offered no more for a while.

use std::time::Duration;

use moka::sync::Cache;

/// An owner who moved to a larger plan gets every type back within this time.
const REMEMBERED: Duration = Duration::from_secs(60 * 60);
const MAX_TYPES: u64 = 10_000;

/// By account id and machine type.
pub(super) struct LeftOut(Cache<(String, String), ()>);

impl Default for LeftOut {
    fn default() -> Self {
        Self(Cache::builder().max_capacity(MAX_TYPES).time_to_live(REMEMBERED).build())
    }
}

impl LeftOut {
    pub fn note(&self, account_id: &str, machine_type: &str) {
        self.0.insert((account_id.to_owned(), machine_type.to_owned()), ());
    }

    pub fn has(&self, account_id: &str, machine_type: &str) -> bool {
        self.0.contains_key(&(account_id.to_owned(), machine_type.to_owned()))
    }
}
