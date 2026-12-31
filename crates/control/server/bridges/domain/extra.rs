//! More bridges for one server: other machines players can come in through, such as one in a country the first
//! cannot be reached from.

use super::Bridge;

/// The most bridges a server can have beside its first.
pub const MAX_EXTRA: usize = 4;

/// A further way in. Everything but where it listens is the server's first bridge's: what it relays, who wakes the
/// server, and what waiting players see.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExtraBridge {
    pub id: String,
    pub server_id: String,
    pub machine_id: String,
    pub port: u16,
    pub links: u8,
    /// As `Bridge::public_host`.
    pub public_host: Option<String>,
    /// Unix seconds.
    pub updated_at: i64,
}

impl ExtraBridge {
    /// The whole bridge, with the rest from `first`. It keeps its ports like an entrance does, so the game can
    /// come to its machine and leave it again.
    pub fn beside(self, first: &Bridge) -> Bridge {
        Bridge {
            machine_id: self.machine_id,
            port: self.port,
            links: self.links,
            public_host: self.public_host,
            entrance: true,
            extra: Some(self.id),
            updated_at: self.updated_at,
            ..first.clone()
        }
    }
}
