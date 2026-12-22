//! The typed `server.properties` editor of Minecraft Java servers: reads the file through the agent and
//! writes back only the keys the owner changed.

mod document;
mod escape;
mod icon;

use std::collections::{BTreeMap, BTreeSet};

use demand_eggs::{Egg, Parser};
use demand_protocol::v1::FileKind;
use sha2::{Digest, Sha256};
use voltrs::{Error, Result};

use super::ServerService;
use crate::machines::application::MachineService;
use crate::servers::domain::Server;

pub use document::PropertiesDocument;
pub use icon::IconChange;
use icon::MAX_ICON;

pub const PROPERTIES_FILE: &str = "server.properties";
const ICON_FILE: &str = "server-icon.png";
const MAX_KEY: usize = 256;

/// The file as it was read, with the hash a save must match.
pub struct PropertiesSnapshot {
    /// `false` when the server has not written the file yet; saving creates it.
    pub exists: bool,
    pub entries: Vec<(String, String)>,
    /// SHA-256 of the bytes read, hex; empty for a missing file.
    pub hash: String,
    /// `server-icon.png`, when the server has one.
    pub icon: Option<Vec<u8>>,
}

/// What the owner changed, against the file with `hash`.
pub struct PropertiesChanges {
    pub hash: String,
    pub changes: BTreeMap<String, String>,
    pub removed: BTreeSet<String>,
    /// `None` leaves the server's icon as it is.
    pub icon: Option<IconChange>,
}

/// Keys the Java reader would split or the file could not hold on one line are refused.
pub fn check_key(key: &str) -> Result<()> {
    let invalid = key.is_empty()
        || key.chars().count() > MAX_KEY
        || key.chars().any(|char| char.is_whitespace() || char.is_control() || matches!(char, '=' | ':'));
    if invalid {
        return Err(Error::bad_request(format!(
            "“{key}” is not a valid key: use up to {MAX_KEY} characters without spaces, “=” or “:”."
        )));
    }
    Ok(())
}

/// The keys of `server.properties` the egg patches before every start, such as `server-port`, when the
/// egg runs a Minecraft Java server; `None` for every other game, Bedrock and proxies included.
///
/// Java eggs patch `server.properties` and either accept the EULA or pick a Java version, which Bedrock
/// eggs, whose file has the same name, do not.
pub fn java_properties(egg: &Egg) -> Option<Vec<String>> {
    let file = egg.files.iter().find(|file| file.path == PROPERTIES_FILE && file.parser == Parser::Properties)?;
    let java = egg.features.iter().any(|feature| matches!(feature.as_str(), "eula" | "java_version"))
        || egg.images.iter().any(|image| image.reference.contains("java"));
    java.then(|| file.find.keys().cloned().collect())
}

fn hash(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

/// The game writes UTF-8 or, in old versions, ISO-8859-1. The flag tells `encode` to write the file back
/// in the encoding it was read in, so untouched non-ASCII bytes stay as they were.
fn decode(bytes: Vec<u8>) -> (String, bool) {
    match String::from_utf8(bytes) {
        Ok(text) => (text, false),
        Err(error) => (error.into_bytes().iter().map(|byte| char::from(*byte)).collect(), true),
    }
}

/// Every character is at most U+00FF in a Latin-1 file: decoded bytes plus edits, which are escaped to ASCII.
fn encode(text: String, latin1: bool) -> Vec<u8> {
    if latin1 {
        text.chars().map(|char| u8::try_from(u32::from(char)).unwrap_or(b'?')).collect()
    } else {
        text.into_bytes()
    }
}

impl ServerService {
    pub async fn read_properties(&self, server: &Server, machines: &MachineService) -> Result<PropertiesSnapshot> {
        let root = self.list_files(server, machines, "").await?;
        let file = |name: &str| root.entries.iter().find(|entry| entry.name == name && entry.kind() == FileKind::File);
        let icon = match file(ICON_FILE).filter(|entry| entry.size <= MAX_ICON) {
            // The icon only decorates the preview; a failed read leaves the default.
            Some(_) => self.read_bytes(server, machines, ICON_FILE).await.ok(),
            None => None,
        };
        if file(PROPERTIES_FILE).is_none() {
            return Ok(PropertiesSnapshot { exists: false, entries: Vec::new(), hash: String::new(), icon });
        }
        let bytes = self.read_bytes(server, machines, PROPERTIES_FILE).await?;
        let hash = hash(&bytes);
        let entries = PropertiesDocument::parse(&decode(bytes).0).entries();
        Ok(PropertiesSnapshot { exists: true, entries, hash, icon })
    }

    /// Applies `changes` to the file as it is now, unless it changed since the owner loaded it.
    pub async fn save_properties(
        &self,
        server: &Server,
        machines: &MachineService,
        changes: PropertiesChanges,
    ) -> Result<()> {
        for key in changes.changes.keys().chain(&changes.removed) {
            check_key(key)?;
        }
        if changes.changes.is_empty() && changes.removed.is_empty() {
            return self.change_icon(server, machines, changes.icon).await;
        }
        let root = self.list_files(server, machines, "").await?;
        let exists = root.entries.iter().any(|entry| entry.name == PROPERTIES_FILE && entry.kind() == FileKind::File);
        let (text, latin1) = if exists {
            let bytes = self.read_bytes(server, machines, PROPERTIES_FILE).await?;
            if hash(&bytes) != changes.hash {
                return Err(conflict());
            }
            decode(bytes)
        } else if changes.hash.is_empty() {
            (String::new(), false)
        } else {
            return Err(conflict());
        };
        let written = PropertiesDocument::parse(&text).apply(&changes.changes, &changes.removed);
        // The icon goes first: when either write fails, the file still has the hash the owner loaded, so saving
        // again does both.
        self.change_icon(server, machines, changes.icon).await?;
        // The agent replaces the file in place; it has no rename over an existing file to make this atomic.
        self.write_file(server, machines, PROPERTIES_FILE, encode(written, latin1), super::MAX_TEXT).await
    }
}

fn conflict() -> Error {
    Error::bad_request("server.properties changed on the machine since it was loaded. Reload it, then save again.")
}

#[cfg(test)]
mod tests {
    use super::{decode, encode};

    #[test]
    fn a_latin1_file_is_written_back_in_latin1() {
        let bytes = b"motd=\xa7aHi\n".to_vec();
        let (text, latin1) = decode(bytes.clone());
        assert!(latin1);
        assert_eq!(encode(text, latin1), bytes);
    }
}
