//! SHA-256 of files, remembered between transfers. A file whose size, times and inode did not change since is
//! not read again; the change time is the kernel's, so a game cannot set it back.

use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::Result;
use cap_std::fs::{File, Metadata, MetadataExt};
use prost::Message;
use sha2::{Digest, Sha256};

use super::CHUNK;

/// A file changed this recently may change again within one tick of the clock its times come from.
const SETTLED_NS: i64 = 2_000_000_000;

#[derive(Clone, PartialEq, Message)]
struct Known {
    #[prost(bytes = "vec", tag = "1")]
    path: Vec<u8>,
    #[prost(uint64, tag = "2")]
    size: u64,
    #[prost(int64, tag = "3")]
    modified: i64,
    #[prost(int64, tag = "4")]
    changed: i64,
    #[prost(uint64, tag = "5")]
    inode: u64,
    #[prost(bytes = "vec", tag = "6")]
    sha256: Vec<u8>,
}

#[derive(Clone, PartialEq, Message)]
struct Saved {
    #[prost(message, repeated, tag = "1")]
    files: Vec<Known>,
}

/// The hashes known for one data directory, kept in a file beside it, where the game cannot write.
pub(super) struct Hashes {
    file: PathBuf,
    known: HashMap<Vec<u8>, Known>,
}

impl Hashes {
    /// What is unreadable counts as unknown: it only costs time.
    pub fn open(file: PathBuf) -> Self {
        let saved =
            std::fs::read(&file).ok().and_then(|bytes| Saved::decode(bytes.as_slice()).ok()).unwrap_or_default();
        Self { file, known: saved.files.into_iter().map(|known| (known.path.clone(), known)).collect() }
    }

    /// The hash of the open file at `path`, read only when it may have changed.
    pub fn of(&mut self, path: &[u8], file: &mut File) -> Result<Vec<u8>> {
        let meta = file.metadata()?;
        if let Some(known) = self.known.get(path).filter(|known| same(known, &meta)) {
            return Ok(known.sha256.clone());
        }
        let sha256 = digest(file)?;
        self.learn(path, &meta, &file.metadata()?, sha256.clone());
        Ok(sha256)
    }

    /// Remembers what a whole read of the file gave, unless it changed between `before` and `after`.
    pub fn learn(&mut self, path: &[u8], before: &Metadata, after: &Metadata, sha256: Vec<u8>) {
        if stamp(before) == stamp(after) && now_ns() - changed_ns(after) >= SETTLED_NS {
            self.trust(path, after, sha256);
        } else {
            self.known.remove(path);
        }
    }

    /// Remembers the hash of a file only the agent writes.
    pub fn trust(&mut self, path: &[u8], after: &Metadata, sha256: Vec<u8>) {
        let known = Known {
            path: path.to_vec(),
            size: after.len(),
            modified: modified_ns(after),
            changed: changed_ns(after),
            inode: after.ino(),
            sha256,
        };
        self.known.insert(path.to_vec(), known);
    }

    /// Writes down what is known of the files `keep` names. Failing costs only time later.
    pub fn save(&mut self, keep: impl Iterator<Item = Vec<u8>>) {
        let files = keep.filter_map(|path| self.known.remove(&path)).collect();
        let _ = write_whole(&self.file, &Saved { files }.encode_to_vec());
    }
}

/// Replaces a small file of the agent's own at once, so a crash leaves the old or the new one.
pub(super) fn write_whole(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let mut name = path.as_os_str().to_owned();
    name.push(".new");
    let temporary = PathBuf::from(name);
    let mut file = std::fs::File::create(&temporary)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    std::fs::rename(&temporary, path)
}

pub(super) fn digest(reader: &mut impl Read) -> Result<Vec<u8>> {
    let mut sha = Sha256::new();
    let mut buffer = vec![0; CHUNK];
    loop {
        match reader.read(&mut buffer)? {
            0 => return Ok(sha.finalize().to_vec()),
            read => sha.update(&buffer[..read]),
        }
    }
}

pub(super) fn modified_ns(meta: &Metadata) -> i64 {
    nanoseconds(meta.mtime(), meta.mtime_nsec())
}

/// Whether both describe the same content, as far as the filesystem tells.
pub(super) fn unchanged(before: &Metadata, after: &Metadata) -> bool {
    stamp(before) == stamp(after)
}

fn changed_ns(meta: &Metadata) -> i64 {
    nanoseconds(meta.ctime(), meta.ctime_nsec())
}

fn stamp(meta: &Metadata) -> (u64, i64, i64, u64) {
    (meta.len(), modified_ns(meta), changed_ns(meta), meta.ino())
}

fn same(known: &Known, meta: &Metadata) -> bool {
    (known.size, known.modified, known.changed, known.inode) == stamp(meta)
}

fn nanoseconds(seconds: i64, rest: i64) -> i64 {
    seconds.saturating_mul(1_000_000_000).saturating_add(rest)
}

fn now_ns() -> i64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    i64::try_from(since.as_nanos()).unwrap_or(i64::MAX)
}
