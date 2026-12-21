//! What each bridged Minecraft server says of itself, learned by pinging it while it runs: its version, first
//! MOTD line, icon and player limit. The sleeping status shows them, so the server looks like itself in the
//! multiplayer list. Kept in a file, so a restart of the agent does not forget them.

use std::collections::HashMap;
use std::io;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::io::{AsyncRead, AsyncWrite};

use super::{motd, packets};
use crate::log;

const PING_TIMEOUT: Duration = Duration::from_secs(5);
/// Above the longest status a client accepts, 32767 characters; a game that sends more is not read further.
const MAX_ANSWER: usize = 256 * 1024;
const MAX_VERSION: usize = 64;
/// A 64 by 64 PNG fits; a client refuses a status longer than 32767 characters as a whole.
const MAX_FAVICON: usize = 30_000;
/// A data URL of base64 that begins with the PNG signature.
const FAVICON_START: &str = "data:image/png;base64,iVBORw0KGgo";
/// More bridged servers than one machine has; the file is not read past what they can take.
const MAX_FILE: u64 = 8 << 20;

/// A server's own status, reduced to what the bridge repeats. The game's answer is untrusted, so every part
/// is checked and capped, and nothing else of it is kept.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Learned {
    pub version: String,
    pub protocol: i32,
    pub max_players: u32,
    /// The first line of the MOTD as a text component.
    pub motd: Option<Value>,
    /// The icon as a PNG data URL.
    pub favicon: Option<String>,
}

impl Learned {
    /// Reads a status answer; `None` when it is no status.
    pub fn from_status(json: &[u8]) -> Option<Self> {
        let status: Value = serde_json::from_slice(json).ok()?;
        let version = &status["version"];
        let name = version["name"].as_str().unwrap_or_default();
        Some(Self {
            version: name.chars().filter(|c| !c.is_control()).take(MAX_VERSION).collect(),
            protocol: i32::try_from(version["protocol"].as_i64()?).ok()?,
            max_players: status["players"]["max"].as_u64().and_then(|max| u32::try_from(max).ok()).unwrap_or(0),
            motd: motd::first_line(&status["description"]),
            favicon: status["favicon"].as_str().filter(|icon| is_icon(icon)).map(str::to_owned),
        })
    }
}

fn is_icon(text: &str) -> bool {
    let base64 = |byte: u8| byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'/' | b'=');
    text.len() <= MAX_FAVICON && text.starts_with(FAVICON_START) && text.bytes().skip(FAVICON_START.len()).all(base64)
}

/// Learned statuses by server id.
#[derive(Clone, Default)]
pub struct LearnedStatuses {
    known: Arc<Mutex<HashMap<String, Learned>>>,
    /// Where they are kept; `None` keeps them in memory only.
    file: Option<Arc<PathBuf>>,
}

impl LearnedStatuses {
    /// Reads what an earlier run kept in `file`; a missing or damaged file starts empty.
    pub fn open(file: Option<PathBuf>) -> Self {
        let kept = file.as_ref().and_then(|path| {
            let small = std::fs::metadata(path).is_ok_and(|found| found.len() <= MAX_FILE);
            small.then(|| std::fs::read(path).ok()).flatten()
        });
        let known = kept.and_then(|json| serde_json::from_slice(&json).ok()).unwrap_or_default();
        Self { known: Arc::new(Mutex::new(known)), file: file.map(Arc::new) }
    }

    pub fn get(&self, server_id: &str) -> Option<Learned> {
        self.lock().get(server_id).cloned()
    }

    /// Asks the running server over `stream` and keeps its answer.
    pub async fn learn<S: AsyncRead + AsyncWrite + Unpin>(&self, server_id: &str, mut stream: S) -> Result<()> {
        let answer = tokio::time::timeout(PING_TIMEOUT, packets::ask_status(&mut stream, MAX_ANSWER))
            .await
            .context("no answer in time")?
            .context("the server did not answer the status request")?;
        let learned = Learned::from_status(&answer).context("the server's status cannot be read")?;
        let changed = self.lock().insert(server_id.to_owned(), learned.clone()).as_ref() != Some(&learned);
        if changed {
            self.save();
        }
        Ok(())
    }

    /// Drops servers that are no longer bridged here.
    pub fn retain(&self, keep: impl Fn(&str) -> bool) {
        let mut known = self.lock();
        let before = known.len();
        known.retain(|id, _| keep(id));
        let changed = known.len() != before;
        drop(known);
        if changed {
            self.save();
        }
    }

    fn save(&self) {
        let Some(path) = self.file.as_deref() else { return };
        // The lock is held while writing, so two saves never mix their temporary files.
        let known = self.lock();
        let temporary = path.with_extension("tmp");
        let written = serde_json::to_vec(&*known)
            .map_err(io::Error::from)
            .and_then(|json| std::fs::write(&temporary, json))
            .and_then(|()| std::fs::rename(&temporary, path));
        if let Err(error) = written {
            log(&format!("bridge: cannot keep server statuses in {}: {error}", path.display()));
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<String, Learned>> {
        self.known.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use tokio::io::AsyncWriteExt;

    use super::*;

    const ICON: &str = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUg==";

    #[test]
    fn keeps_only_the_checked_parts_of_an_untrusted_status() {
        let status = serde_json::json!({
            "version": { "name": "NeoForge 1.21.1\n", "protocol": 767 },
            "players": { "max": 12, "online": 3, "sample": [{ "name": "Alex", "id": "x" }] },
            "description": "OceanBlock\nSecond line",
            "favicon": ICON,
            "forgeData": { "mods": ["a"] },
        });
        let learned = Learned::from_status(status.to_string().as_bytes()).unwrap();
        assert_eq!((learned.version.as_str(), learned.protocol, learned.max_players), ("NeoForge 1.21.1", 767, 12));
        assert_eq!(learned.motd, Some(serde_json::json!({ "text": "OceanBlock" })));
        assert_eq!(learned.favicon.as_deref(), Some(ICON));

        for bad in ["https://evil.example/icon.png", "data:image/png;base64,iVBORw0KGgo\"}", &ICON.repeat(1000)] {
            let status = serde_json::json!({ "version": { "protocol": 767 }, "favicon": bad });
            assert_eq!(Learned::from_status(status.to_string().as_bytes()).unwrap().favicon, None);
        }
        assert_eq!(Learned::from_status(b"[]"), None);
    }

    #[tokio::test]
    async fn a_modded_servers_status_is_learned_over_the_wire() {
        // The mod list has no fixed shape between loaders; the rest is still read.
        let json =
            serde_json::json!({ "version": { "name": "NeoForge", "protocol": 767 }, "forgeData": 1 }).to_string();
        let (client, mut server) = tokio::io::duplex(4096);
        let game = async {
            packets::read_handshake(&mut server).await.unwrap();
            packets::read_packet(&mut server).await.unwrap();
            server.write_all(&packets::packet(0, &packets::string(&json))).await.unwrap();
        };
        let statuses = LearnedStatuses::default();
        let (learned, ()) = tokio::join!(statuses.learn("s1", client), game);
        learned.unwrap();
        assert_eq!(statuses.get("s1").unwrap().version, "NeoForge");
    }

    #[test]
    fn statuses_survive_a_restart_and_a_damaged_file_starts_empty() {
        let path = std::env::temp_dir().join(format!("demand-learned-{}.json", std::process::id()));
        let learned =
            Learned { version: "1.21".into(), protocol: 767, max_players: 5, motd: None, favicon: Some(ICON.into()) };
        let statuses = LearnedStatuses::open(Some(path.clone()));
        statuses.lock().insert("s1".into(), learned.clone());
        statuses.save();
        let reopened = LearnedStatuses::open(Some(path.clone()));
        assert_eq!(reopened.get("s1"), Some(learned));
        reopened.retain(|_| false);
        assert_eq!(LearnedStatuses::open(Some(path.clone())).get("s1"), None);
        std::fs::write(&path, "{").unwrap();
        assert_eq!(LearnedStatuses::open(Some(path.clone())).get("s1"), None);
        std::fs::remove_file(path).unwrap();
    }
}
