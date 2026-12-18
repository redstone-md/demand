//! Checks a new snapshot from what the storage holds, before it may count as the server's restore point:
//! its tree is read back and must hold the files and bytes the backup read, and every pack the backup added
//! is downloaded and its SHA-256 compared with its name.

use std::collections::HashSet;
use std::sync::Arc;

use anyhow::{Result, bail};
use rustic_core::repofile::{NodeType, SnapshotFile};
use rustic_core::{FileType, Id, IndexedTree, LsOptions, Repository, WriteBackend};
use sha2::{Digest, Sha256};

use super::repository::rustic;

pub fn snapshot<S: IndexedTree>(
    repository: &Repository<S>,
    backend: &Arc<dyn WriteBackend>,
    snapshot: &SnapshotFile,
    packs_before: &HashSet<Id>,
) -> Result<()> {
    let summary = snapshot.summary.clone().unwrap_or_default();
    let (files, bytes) = tree_totals(repository, snapshot)?;
    if files != summary.total_files_processed || bytes != summary.total_bytes_processed {
        bail!(
            "the snapshot holds {files} files and {bytes} bytes, but the backup read {} files and {} bytes",
            summary.total_files_processed,
            summary.total_bytes_processed
        );
    }
    for pack in backend.list(FileType::Pack).map_err(rustic)? {
        if packs_before.contains(&pack) {
            continue;
        }
        let content = backend.read_full(FileType::Pack, &pack).map_err(rustic)?;
        if hex::encode(Sha256::digest(&content)) != pack.to_hex().as_str() {
            bail!("pack {} in the storage is damaged", pack.to_hex().as_str());
        }
    }
    Ok(())
}

/// Regular files and their bytes under the snapshot's root, read from the stored trees.
fn tree_totals<S: IndexedTree>(repository: &Repository<S>, snapshot: &SnapshotFile) -> Result<(u64, u64)> {
    let root = repository.node_from_snapshot_and_path(snapshot, "").map_err(rustic)?;
    let (mut files, mut bytes) = (0, 0);
    for entry in repository.ls(&root, &LsOptions::default()).map_err(rustic)? {
        let (_, node) = entry.map_err(rustic)?;
        if node.node_type == NodeType::File {
            files += 1;
            bytes += node.meta.size;
        }
    }
    Ok((files, bytes))
}
