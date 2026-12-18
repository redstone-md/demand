//! Rights as stored in columns, shared by grants and invites.

use crate::access::domain::{Capability, Preset, Rights, Scope};

/// The columns `preset`, `capabilities`, `scope_all` and `server_ids`.
pub struct RightsColumns {
    pub preset: String,
    pub capabilities: String,
    pub scope_all: bool,
    pub server_ids: String,
}

impl From<&Rights> for RightsColumns {
    fn from(rights: &Rights) -> Self {
        let capabilities = rights.capabilities.iter().map(|c| c.as_str()).collect::<Vec<_>>().join(",");
        let (scope_all, server_ids) = match &rights.scope {
            Scope::All => (true, String::new()),
            Scope::Servers { ids } => (false, ids.join(",")),
        };
        Self { preset: rights.preset.as_str().to_owned(), capabilities, scope_all, server_ids }
    }
}

impl From<RightsColumns> for Rights {
    fn from(columns: RightsColumns) -> Self {
        // Rows of a preset follow the preset's current definition; unknown names fall back to nothing.
        let preset = Preset::parse(&columns.preset).unwrap_or(Preset::Custom);
        let capabilities = preset
            .capabilities()
            .unwrap_or_else(|| columns.capabilities.split(',').filter_map(Capability::parse).collect());
        let scope = if columns.scope_all {
            Scope::All
        } else {
            Scope::Servers {
                ids: columns.server_ids.split(',').filter(|id| !id.is_empty()).map(str::to_owned).collect(),
            }
        };
        Self { preset, capabilities, scope }
    }
}
