//! A claim on a key in a shared set, held until dropped.

use std::collections::HashSet;
use std::sync::Mutex;

pub(super) struct Claim<'a> {
    set: &'a Mutex<HashSet<String>>,
    key: String,
}

impl<'a> Claim<'a> {
    /// The claim, or `None` while someone else holds it.
    pub(super) fn take(set: &'a Mutex<HashSet<String>>, key: &str) -> Option<Self> {
        let fresh = set.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).insert(key.to_owned());
        fresh.then(|| Self { set, key: key.to_owned() })
    }
}

impl Drop for Claim<'_> {
    fn drop(&mut self) {
        self.set.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).remove(&self.key);
    }
}
