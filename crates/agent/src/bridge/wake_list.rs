//! Who may start a sleeping server by knocking at its bridge.

use std::collections::BTreeSet;

use demand_protocol::v1::WakeList as Spec;

/// The players on a server's list. The bridge takes a name or a SteamID as it is told: the game checks whose it
/// is, once it runs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WakeList {
    names: BTreeSet<String>,
    steam_ids: BTreeSet<u64>,
}

impl WakeList {
    pub fn of(spec: &Spec) -> Self {
        Self {
            names: spec.names.iter().map(|name| name.to_lowercase()).collect(),
            steam_ids: spec.steam_ids.iter().copied().collect(),
        }
    }

    pub fn has_name(&self, name: &str) -> bool {
        self.names.contains(&name.to_lowercase())
    }

    pub fn has_steam_id(&self, steam_id: u64) -> bool {
        self.steam_ids.contains(&steam_id)
    }
}
