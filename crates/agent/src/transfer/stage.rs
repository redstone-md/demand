//! Files on their way in. Each is kept under a name made from its path, in a folder only the agent uses, so a
//! transfer that broke off finds what arrived, and a planted path cannot reach anything.

use std::collections::HashSet;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use cap_std::ambient_authority;
use cap_std::fs::{Dir, File, OpenOptions};
use demand_protocol::v1::TransferFileEnd;
use demand_protocol::v1::transfer_frame::Body;
use sha2::{Digest, Sha256};

use super::CHUNK;
use super::hashes::digest;
use super::link::{Link, unexpected};

pub(super) struct Stage {
    pub parts: Dir,
}

/// How one file arrived.
pub(super) enum Arrival {
    Whole(TransferFileEnd),
    /// It changed while it was read, or was damaged on the way.
    Again,
    Gone,
}

impl Stage {
    pub fn open(parts: &Path) -> Result<Self> {
        std::fs::create_dir_all(parts).context("cannot create the folder for the copy")?;
        Ok(Self { parts: Dir::open_ambient_dir(parts, ambient_authority())? })
    }

    pub fn is_empty(&self) -> Result<bool> {
        Ok(self.parts.entries()?.next().is_none())
    }

    pub fn name(path: &[u8]) -> PathBuf {
        PathBuf::from(hex::encode(Sha256::digest(path)))
    }

    /// The bytes of `path` that arrived earlier.
    pub fn held(&self, path: &[u8]) -> u64 {
        self.parts.symlink_metadata(Self::name(path)).map_or(0, |meta| meta.len())
    }

    /// Whether the whole file arrived earlier.
    pub fn whole(&self, path: &[u8], sha256: &[u8]) -> Result<bool> {
        let mut file = self.parts.open(Self::name(path))?;
        Ok(digest(&mut file)? == sha256)
    }

    pub fn forget(&self, path: &[u8]) {
        let _ = self.parts.remove_file(Self::name(path));
    }

    /// Deletes parts of files the copy no longer has.
    pub fn keep_only(&self, names: &HashSet<PathBuf>) -> Result<()> {
        for entry in self.parts.entries()? {
            let name = PathBuf::from(entry?.file_name());
            if !names.contains(&name) {
                self.parts.remove_file(&name)?;
            }
        }
        Ok(())
    }

    /// Takes the rest of `path` from `link`, after the first `offset` bytes, which are here already.
    pub fn take(
        &self,
        index: u32,
        path: &[u8],
        offset: u64,
        link: &mut Link,
        arrived: &mut dyn FnMut(u64),
    ) -> Result<Arrival> {
        let mut sha = Sha256::new();
        let mut file = self.resume(path, offset, &mut sha)?;
        let mut size = offset;
        let end = loop {
            match link.next()? {
                Body::Chunk(bytes) => {
                    file.write_all(&bytes).context("cannot write the copy")?;
                    sha.update(&bytes);
                    size += bytes.len() as u64;
                    arrived(bytes.len() as u64);
                }
                Body::End(end) if end.index == index => break end,
                _ => return unexpected(),
            }
        };
        if end.gone {
            self.forget(path);
            return Ok(Arrival::Gone);
        }
        if end.sha256 == sha.finalize().to_vec() && end.size == size {
            return Ok(Arrival::Whole(end));
        }
        self.forget(path);
        Ok(Arrival::Again)
    }

    fn resume(&self, path: &[u8], offset: u64, sha: &mut Sha256) -> Result<File> {
        let mut options = OpenOptions::new();
        options.read(true).write(true).create(true).truncate(false);
        let mut file = self.parts.open_with(Self::name(path), &options).context("cannot write the copy")?;
        file.set_len(offset)?;
        let mut buffer = vec![0; CHUNK];
        loop {
            match file.read(&mut buffer)? {
                0 => break,
                read => sha.update(&buffer[..read]),
            }
        }
        file.seek(SeekFrom::Start(offset))?;
        Ok(file)
    }
}
