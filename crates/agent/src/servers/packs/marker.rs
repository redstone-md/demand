//! `.demand/pack.json` in the data directory: the pack that is installed and the files it brought. It travels
//! with the data, so a restored backup knows its pack. The game can write it, so nothing it says is trusted
//! beyond the data directory: every path in it goes through the capability handle.

use std::collections::BTreeMap;
use std::io::Read;
use std::path::Path;

use cap_std::fs::Dir;
use serde::{Deserialize, Serialize};

use crate::servers::browse::explain;
use crate::servers::trees::site::Site;

/// Folder of the agent's own files in a server's data; packs may not write into it.
pub const FOLDER: &str = ".demand";
const MARKER: &str = ".demand/pack.json";
const DRAFT: &str = ".demand/pack.json.part";
/// The largest pack, of forty thousand files, stays below this.
const MAX_BYTES: u64 = 32 << 20;

/// SHA-1 by path.
pub type Files = BTreeMap<String, String>;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Installed {
    /// Empty while no pack is fully installed.
    pub id: String,
    /// `Pack.loader` of the last successful installer run; empty while one is under way.
    pub loader: String,
    pub files: Files,
    /// What an install that did not finish was writing, so the next one knows these files as its own.
    pub pending: Files,
    /// The loader and libraries an installer brought with the pack. A pack of another kind leaves them, since its
    /// loader may use the same; another installer's pack replaces them.
    pub brought: Files,
}

impl Installed {
    /// What is noted, or nothing for a server without a pack; a damaged note counts as none.
    pub fn read(dir: &Dir) -> Self {
        let regular = dir.symlink_metadata(MARKER).is_ok_and(|meta| meta.is_file() && meta.len() <= MAX_BYTES);
        let mut text = String::new();
        if !regular || dir.open(MARKER).map(|file| file.take(MAX_BYTES).read_to_string(&mut text)).is_err() {
            return Self::default();
        }
        serde_json::from_str(&text).unwrap_or_default()
    }

    /// Replaces the note as a whole, so a crash leaves the old one or the new one.
    pub fn write(&self, dir: &Dir) -> Result<(), String> {
        let site = Site { dir };
        let failed = |error| explain(MARKER, error);
        site.make_parents(&site.entry(DRAFT)?)?;
        site.clear(Path::new(DRAFT)).map_err(failed)?;
        let file = site.make_file(Path::new(DRAFT)).map_err(failed)?;
        serde_json::to_writer(std::io::BufWriter::new(&file), self).map_err(|error| failed(error.into()))?;
        file.sync_all().map_err(failed)?;
        dir.rename(DRAFT, dir, MARKER).map_err(failed)
    }

    /// Whether the pack put this very content at `path`: nobody changed it since.
    pub fn owns(&self, path: &str, sha1: &str) -> bool {
        [&self.files, &self.pending].into_iter().any(|files| files.get(path).is_some_and(|own| own == sha1))
    }
}
