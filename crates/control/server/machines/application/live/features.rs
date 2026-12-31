//! What each connected agent said it can do.

use demand_protocol::v1::Feature;

use super::Live;

impl Live {
    /// Stores the features the agent of connection `serial` announced.
    pub fn set_features(&self, id: &str, serial: u64, features: Vec<i32>) {
        if let Some(entry) = self.lock().get_mut(id).filter(|entry| entry.serial == serial) {
            entry.features = features;
        }
    }

    /// The features of machine `id`'s agent; `None` while it is offline.
    pub fn features(&self, id: &str) -> Option<Vec<i32>> {
        self.lock().get(id).map(|entry| entry.features.clone())
    }

    /// The connected machines whose agent has `feature`.
    pub fn having(&self, feature: Feature) -> Vec<String> {
        let entries = self.lock();
        let able = entries.iter().filter(|(_, entry)| entry.features.contains(&feature.into()));
        able.map(|(id, _)| id.clone()).collect()
    }
}
