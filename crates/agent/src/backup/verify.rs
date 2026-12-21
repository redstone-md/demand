//! Checks a new snapshot from what the storage holds, before it may count as the server's restore point:
//! its tree is read back and must hold the files and bytes the backup read, and every pack the backup added
//! is downloaded and its SHA-256 compared with its name.

use std::collections::HashSet;
use std::sync::Arc;

use anyhow::{Result, bail};
use demand_backup_core::{Totals, rustic, totals};
use rustic_core::repofile::SnapshotFile;
use rustic_core::{FileType, Id, IndexedTree, Repository, WriteBackend};
use sha2::{Digest, Sha256};

pub fn snapshot<S: IndexedTree>(
    repository: &Repository<S>,
    backend: &Arc<dyn WriteBackend>,
    snapshot: &SnapshotFile,
    packs_before: &HashSet<Id>,
) -> Result<()> {
    let summary = snapshot.summary.clone().unwrap_or_default();
    let Totals { files, bytes, links, link_bytes } = totals(repository, snapshot, "")?;
    // The backup's summary counts a symbolic link as a file, and adds its size only when the link is
    // unchanged since the previous snapshot.
    let files = files + links;
    let expected_bytes = bytes..=bytes + link_bytes;
    if files != summary.total_files_processed || !expected_bytes.contains(&summary.total_bytes_processed) {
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
