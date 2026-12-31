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
    /// As `Bridge::countries`; a country is on one bridge of a server at most.
    pub countries: Vec<String>,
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
            countries: self.countries,
            entrance: true,
            extra: Some(self.id),
            updated_at: self.updated_at,
            ..first.clone()
        }
    }
}

/// Country codes out of a list with commas: in upper case, each once, in order. What is not two letters is left out.
pub fn codes(list: &str) -> Vec<String> {
    let mut codes: Vec<String> = list.split(',').map(|code| code.trim().to_ascii_uppercase()).collect();
    codes.retain(|code| code.len() == 2 && code.bytes().all(|letter| letter.is_ascii_uppercase()));
    codes.sort_unstable();
    codes.dedup();
    codes
}
