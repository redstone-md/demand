//! The rights form: a preset, or capabilities and servers when it is Custom.

use voltrs::{Error, Result};

use crate::access::domain::{Capability, Preset, Rights, Scope};

/// What the invite and member forms send.
pub struct RightsDraft {
    pub preset: String,
    /// Capability names, for Custom.
    pub capabilities: Vec<String>,
    /// Whether the grant covers every server, now and later.
    pub all_servers: bool,
    pub servers: Vec<String>,
}

impl RightsDraft {
    /// Checks the draft against the owner's servers, `owner_servers`.
    pub fn settle(self, owner_servers: &[String]) -> Result<Rights> {
        let preset = Preset::parse(self.preset.trim()).ok_or_else(|| invalid("preset", "Choose a preset."))?;
        let mut capabilities = match preset.capabilities() {
            Some(capabilities) => capabilities,
            None => self.capabilities.iter().filter_map(|name| Capability::parse(name.trim())).collect(),
        };
        if capabilities.is_empty() {
            return Err(invalid("capabilities", "Tick at least one permission."));
        }
        // Every other server permission works on a server the member can see.
        if capabilities.iter().any(|c| c.is_server()) && !capabilities.contains(&Capability::ServerView) {
            capabilities.push(Capability::ServerView);
        }
        capabilities.sort();
        capabilities.dedup();
        // Ownership covers the whole account; a list of servers would not mean anything there.
        let scope = if self.all_servers || preset.is_ownership() {
            Scope::All
        } else {
            let mut ids: Vec<String> = self.servers.into_iter().map(|id| id.trim().to_owned()).collect();
            ids.retain(|id| !id.is_empty());
            ids.sort();
            ids.dedup();
            if ids.is_empty() && capabilities.iter().any(|c| c.is_server()) {
                return Err(invalid("servers", "Choose the servers, or all servers."));
            }
            if ids.iter().any(|id| !owner_servers.contains(id)) {
                return Err(invalid("servers", "Choose servers of this account."));
            }
            Scope::Servers { ids }
        };
        Ok(Rights { preset, capabilities, scope })
    }
}

fn invalid(field: &str, message: &str) -> Error {
    Error::validation([(field, message.to_owned())])
}
