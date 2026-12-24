//! What is wrong with a repository that cannot be restored, and making it usable again. Every file of a restic
//! repository but its config is named by the SHA-256 of its content, so damage shows without the password.

use std::collections::HashSet;
use std::fmt;
use std::sync::Arc;

use anyhow::{Context, Result};
use rustic_core::repofile::IndexFile;
use rustic_core::{FileType, Id, RepairIndexOptions, WriteBackend};
use sha2::{Digest, Sha256};

use crate::store::{Store, rustic};

/// Why a repository does not restore.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flaw {
    NoRepository,
    /// So many packs the index names are not in the storage.
    Missing(usize),
    /// The content of a file is not what its name says.
    Damaged(FileType, Id),
    /// The storage lists a file and does not give its content.
    Unreadable(FileType, Id),
}

impl fmt::Display for Flaw {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoRepository => f.write_str("there is no backup repository in the storage"),
            Self::Missing(1) => f.write_str("1 data file is missing from the storage"),
            Self::Missing(count) => write!(f, "{count} data files are missing from the storage"),
            Self::Damaged(kind, id) => {
                write!(f, "{}/{} in the storage is damaged", kind.dirname(), id.to_hex().as_str())
            }
            Self::Unreadable(kind, id) => {
                write!(f, "{}/{} in the storage cannot be read", kind.dirname(), id.to_hex().as_str())
            }
        }
    }
}

/// Looks for the damage behind a failed restore, reading the whole repository if need be; `None` when it is whole.
/// An error means that the storage does not answer, which says nothing about the backups.
pub fn diagnose(open: &dyn Fn() -> Result<Store>) -> Result<Option<Flaw>> {
    let store = open()?;
    let backend = store.backend.clone();
    if !store.exists()? {
        return Ok(Some(Flaw::NoRepository));
    }
    // Small files first; a broken index would hide which packs are missing.
    for kind in [FileType::Key, FileType::Snapshot, FileType::Index] {
        if let Some(flaw) = first_flaw(&backend, kind)? {
            return Ok(Some(flaw));
        }
    }
    let present: HashSet<Id> = backend.list(FileType::Pack).map_err(rustic)?.into_iter().collect();
    let mut missing = HashSet::new();
    for index in store.open()?.stream_files::<IndexFile>().map_err(rustic)? {
        let packs = index.map_err(rustic)?.1.packs;
        missing.extend(packs.iter().map(|pack| *pack.id).filter(|id| !present.contains(id)));
    }
    if !missing.is_empty() {
        return Ok(Some(Flaw::Missing(missing.len())));
    }
    first_flaw(&backend, FileType::Pack)
}

/// The first file of `kind` that does not hold what its name says.
fn first_flaw(backend: &Arc<dyn WriteBackend>, kind: FileType) -> Result<Option<Flaw>> {
    for id in backend.list(kind).map_err(rustic)? {
        if let Some(flaw) = examine(backend, kind, id)? {
            return Ok(Some(flaw));
        }
    }
    Ok(None)
}

/// What is wrong with one file. Only the same wrong content twice counts as damage, since damaged files are deleted.
fn examine(backend: &Arc<dyn WriteBackend>, kind: FileType, id: Id) -> Result<Option<Flaw>> {
    let look = || {
        let content = backend.read_full(kind, &id).map_err(rustic)?;
        anyhow::Ok(hex::encode(Sha256::digest(&content)) == id.to_hex().as_str())
    };
    let mut wrong = 0;
    for _ in 0..READS {
        match look() {
            Ok(true) => return Ok(None),
            Ok(false) => wrong += 1,
            Err(_) => {}
        }
        if wrong == 2 {
            return Ok(Some(Flaw::Damaged(kind, id)));
        }
    }
    // If the storage does not even list, nothing was learned about the file.
    backend.list(kind).map_err(rustic).context("the storage stopped answering")?;
    Ok(Some(Flaw::Unreadable(kind, id)))
}

/// Tries at one file, so that a hiccup leaves two to tell damage by.
const READS: usize = 3;

/// Deletes damaged files and rebuilds the index from the packs that are left, so that the next backup stores what
/// was lost again if the server still has it. Without this it would find the lost data in the index and skip it.
/// Earlier snapshots that need data nobody has any more stay listed and do not restore.
pub fn repair(open: &dyn Fn() -> Result<Store>) -> Result<()> {
    let store = open()?;
    if !store.exists()? {
        return Ok(());
    }
    let backend = store.backend.clone();
    // Proves the password first: nothing is deleted from a repository that cannot be opened anyway.
    drop(store.open()?);
    for kind in [FileType::Snapshot, FileType::Index, FileType::Pack] {
        for id in backend.list(kind).map_err(rustic)? {
            match examine(&backend, kind, id)? {
                None => {}
                Some(Flaw::Damaged(..)) => {
                    backend.remove(kind, &id, false).map_err(rustic).context("cannot delete a damaged file")?;
                }
                // It may be whole and only out of reach, so it is not for us to delete.
                Some(flaw) => anyhow::bail!("{flaw}"),
            }
        }
    }
    open()?
        .open()?
        .repair_index(&RepairIndexOptions::default(), false)
        .map_err(rustic)
        .context("cannot repair the index")
}
