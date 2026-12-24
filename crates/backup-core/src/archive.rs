//! Reading snapshots back: finding one, counting what it holds, and restoring it into a folder.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;

use anyhow::{Context, Result};
use rustic_core::repofile::{NodeType, SnapshotFile};
use rustic_core::{IndexedFullStatus, IndexedTree, LocalDestination, LsOptions, Repository, RestoreOptions};

use crate::store::{Store, newest_first, rustic};

/// Snapshots record the data under this path, so a restore does not depend on where an agent keeps it.
pub const SNAPSHOT_ROOT: &str = "/data";

/// Regular files, their bytes, and symbolic links.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Totals {
    pub files: u64,
    pub bytes: u64,
    /// Counted apart from files: a restore can drop links (rustic does not create them on Windows) while
    /// every file arrives.
    pub links: u64,
    /// The sizes recorded for the links; not part of `bytes`.
    pub link_bytes: u64,
}

/// An opened repository with its full index loaded, ready to restore from.
pub struct Archive {
    pub(crate) repository: Repository<IndexedFullStatus>,
}

impl Archive {
    /// Opens and indexes the repository; reading the index is the slow part on a large repository.
    pub fn open(store: Store) -> Result<Self> {
        Ok(Self { repository: store.open()?.to_indexed().map_err(rustic)? })
    }

    /// Every snapshot, newest first.
    pub fn snapshots(&self) -> Result<Vec<SnapshotFile>> {
        Ok(newest_first(self.repository.get_all_snapshots().map_err(rustic)?))
    }

    /// The snapshot named by `wanted`: `latest`, empty for the latest, or an id or its unique prefix.
    pub fn snapshot(&self, wanted: &str) -> Result<SnapshotFile> {
        let wanted = if wanted.is_empty() { "latest" } else { wanted };
        self.repository.get_snapshot_from_str(wanted, |_| true).map_err(rustic).context("no such snapshot")
    }

    /// What the snapshot holds under [`SNAPSHOT_ROOT`], read from its stored trees.
    pub fn totals(&self, snapshot: &SnapshotFile) -> Result<Totals> {
        totals(&self.repository, snapshot, SNAPSHOT_ROOT)
    }

    /// Restores the contents of [`SNAPSHOT_ROOT`] into `folder`, which must exist and should be empty.
    /// `started` runs once the plan is made, right before data is read, so callers can switch their stage.
    pub fn restore(&self, snapshot: &SnapshotFile, folder: &Path, started: impl FnOnce()) -> Result<()> {
        // An empty path would become `/` below and restore over the filesystem root.
        anyhow::ensure!(!folder.as_os_str().is_empty(), "no folder to restore into");
        let root = self.repository.node_from_snapshot_and_path(snapshot, SNAPSHOT_ROOT).map_err(rustic)?;
        // `display()` would replace bytes that are not UTF-8 and restore into a folder nobody checked.
        let folder = folder.to_str().context("the folder's path is not valid UTF-8")?;
        let target = format!("{folder}/");
        let destination = LocalDestination::new(&target, true, false).map_err(rustic)?;
        let nodes = self.repository.ls(&root, &LsOptions::default()).map_err(rustic)?;
        let options = RestoreOptions::default();
        let plan = self.repository.prepare_restore(&options, nodes.clone(), &destination, false).map_err(rustic)?;
        started();
        // rustic panics in its reader threads when a pack cannot be read or decrypted.
        let restored = catch_unwind(AssertUnwindSafe(|| self.repository.restore(plan, &options, nodes, &destination)));
        restored.map_or_else(
            |_| anyhow::bail!("part of the backup cannot be read or written"),
            |ended| ended.map_err(rustic),
        )
    }
}

/// Regular files, their bytes and symbolic links under `path` in the snapshot.
pub fn totals<S: IndexedTree>(repository: &Repository<S>, snapshot: &SnapshotFile, path: &str) -> Result<Totals> {
    let root = repository.node_from_snapshot_and_path(snapshot, path).map_err(rustic)?;
    let mut totals = Totals::default();
    for entry in repository.ls(&root, &LsOptions::default()).map_err(rustic)? {
        let (_, node) = entry.map_err(rustic)?;
        match node.node_type {
            NodeType::File => {
                totals.files += 1;
                totals.bytes += node.meta.size;
            }
            NodeType::Symlink { .. } => {
                totals.links += 1;
                totals.link_bytes += node.meta.size;
            }
            _ => {}
        }
    }
    Ok(totals)
}
