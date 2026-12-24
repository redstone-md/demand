//! What a pack puts into the data directory: its downloads and the folders of its archive, as one list.

use std::collections::BTreeMap;
use std::io::{BufReader, Read};
use std::path::{Component, Path, PathBuf};

use cap_std::fs::Dir;
use demand_protocol::v1::Pack;
use zip::ZipArchive;

use super::download::cached;
use super::marker::{FOLDER, Files};
use crate::servers::browse::explain;
use crate::servers::digests::digest;
use crate::servers::trees::archive::{Limits, broken, plan};

const MAX_BYTES: u64 = 40 << 30;
const MAX_FILES: u32 = 200_000;
/// What the loader's installer owns; a pack made for another setup would break it.
const INSTALLER_FOLDERS: [&str; 2] = ["libraries", "versions"];
/// Files in the root that start a server elsewhere, or that Demand writes itself.
const INSTALLER_ENDINGS: [&str; 5] = [".jar", ".sh", ".bat", ".ps1", "_args.txt"];
const EULA: &str = "eula.txt";

pub enum Source {
    /// A verified download, by its path in the cache.
    Download(PathBuf),
    /// An entry of the pack's archive.
    Entry(usize),
    /// Already in place with the right content.
    Present,
}

pub struct Item {
    pub source: Source,
    pub sha1: String,
}

pub type Archive = ZipArchive<BufReader<std::fs::File>>;

#[derive(Default)]
pub struct Contents {
    pub items: BTreeMap<String, Item>,
    pub archive: Option<Archive>,
    /// Bytes the archive adds.
    pub bytes: u64,
}

impl Contents {
    /// Lists every file with its digest. Later folders of the archive win over earlier ones, and all of them
    /// over the downloads, as the pack formats say.
    pub fn read(dir: &Dir, pack: &Pack, present: impl Fn(&str) -> Option<String>) -> Result<Self, String> {
        let mut items = BTreeMap::new();
        for file in pack.files.iter().filter(|file| !reserved(Path::new(&file.path))) {
            let Some(remote) = &file.file else { continue };
            let path = cached(remote);
            let item = match open(dir, &path) {
                Ok(downloaded) => {
                    let sha1 = match remote.sha1.to_ascii_lowercase() {
                        // A download is checked against one digest: the SHA-1 only when it is the only one.
                        sha1 if remote.sha512.is_empty() => sha1,
                        _ => digest(downloaded).map_err(|error| explain(&file.path, error))?,
                    };
                    Item { source: Source::Download(path), sha1 }
                }
                Err(message) => Item { source: Source::Present, sha1: present(&file.path).ok_or(message)? },
            };
            items.insert(file.path.clone(), item);
        }
        let mut contents = Self { items, archive: None, bytes: 0 };
        if let Some(remote) = &pack.archive {
            let file = open(dir, &cached(remote))?;
            let mut archive = ZipArchive::new(BufReader::new(file)).map_err(broken)?;
            contents.unpack(&mut archive, &pack.overrides)?;
            contents.archive = Some(archive);
        }
        Ok(contents)
    }

    fn unpack(&mut self, archive: &mut Archive, overrides: &[String]) -> Result<(), String> {
        let (found, _) = plan(archive, "", &Limits::new(MAX_BYTES, MAX_FILES))?;
        for folder in overrides {
            for entry in found.iter().filter(|entry| !entry.folder) {
                let Ok(path) = entry.path.strip_prefix(folder) else { continue };
                if reserved(path) {
                    continue;
                }
                let name = path.to_string_lossy().into_owned();
                let file = archive.by_index(entry.index).map_err(broken)?;
                self.bytes += file.size();
                let sha1 = digest(file.take(MAX_BYTES)).map_err(|error| format!("Cannot unpack {name}: {error}"))?;
                self.items.insert(name, Item { source: Source::Entry(entry.index), sha1 });
            }
        }
        Ok(())
    }

    pub fn files(&self) -> Files {
        self.items.iter().map(|(path, item)| (path.clone(), item.sha1.clone())).collect()
    }
}

/// Whether a path belongs to the agent, the installer or Demand rather than to a pack.
pub fn reserved(path: &Path) -> bool {
    let mut parts = path.components();
    let Some(Component::Normal(first)) = parts.next() else { return true };
    let first = first.to_string_lossy().to_lowercase();
    if parts.next().is_some() {
        return first == FOLDER || INSTALLER_FOLDERS.contains(&first.as_str());
    }
    first == FOLDER || first == EULA || INSTALLER_ENDINGS.iter().any(|ending| first.ends_with(ending))
}

pub fn open(dir: &Dir, path: &Path) -> Result<std::fs::File, String> {
    let name = path.to_string_lossy();
    if dir.symlink_metadata(path).is_ok_and(|meta| !meta.is_file()) {
        return Err(format!("{name} is not a file"));
    }
    dir.open(path).map(cap_std::fs::File::into_std).map_err(|error| explain(&name, error))
}

/// An entry held in memory, for a jar inside the archive whose own list of files is read.
pub fn bytes(archive: &mut Archive, index: usize) -> Result<std::io::Cursor<Vec<u8>>, String> {
    const MAX_JAR: u64 = 512 << 20;
    let mut content = Vec::new();
    let entry = archive.by_index(index).map_err(broken)?;
    entry.take(MAX_JAR).read_to_end(&mut content).map_err(|error| format!("Cannot read the archive: {error}"))?;
    Ok(std::io::Cursor::new(content))
}
