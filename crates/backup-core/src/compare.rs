//! Comparing a restored folder with its snapshot, from the disk: rustic authenticates each part it reads from the
//! storage, but does not look at what arrived in the files.

use std::fs::File;
use std::io::Read;
use std::path::Path;

use anyhow::{Context, Result};
use rustic_core::LsOptions;
use rustic_core::repofile::{Node, NodeType, SnapshotFile};
use sha2::{Digest, Sha256};

use crate::archive::{Archive, SNAPSHOT_ROOT};
use crate::store::rustic;

/// A difference between a snapshot and what was restored from it, for the user.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Difference(pub String);

impl Archive {
    /// Compares every file, folder and link under `folder` with the snapshot it was restored from: that it is there,
    /// its size, and the SHA-256 of its content. Returns the first difference; `progress` gets the bytes compared so far.
    pub fn compare(
        &self,
        snapshot: &SnapshotFile,
        folder: &Path,
        mut progress: impl FnMut(u64),
    ) -> Result<Option<Difference>> {
        let root = self.repository.node_from_snapshot_and_path(snapshot, SNAPSHOT_ROOT).map_err(rustic)?;
        let (mut entries, mut done) = (0, 0);
        for entry in self.repository.ls(&root, &LsOptions::default()).map_err(rustic)? {
            let (path, node) = entry.map_err(rustic)?;
            let target = folder.join(&path);
            let differs = |what: &str| Ok(Some(Difference(format!("{} {what}", path.display()))));
            // Sockets and devices hold no data, and creating them needs rights an agent may lack.
            if !matches!(node.node_type, NodeType::File | NodeType::Dir | NodeType::Symlink { .. }) {
                continue;
            }
            let found = match target.symlink_metadata() {
                Ok(found) => found,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => return differs("was not restored"),
                Err(error) => return Err(error).with_context(|| format!("cannot look at {}", target.display())),
            };
            entries += 1;
            match &node.node_type {
                NodeType::File if !found.is_file() => return differs("is not a file"),
                NodeType::File => {
                    if !self.same_content(&node, &target, |bytes| progress(done + bytes))? {
                        return differs("has other content");
                    }
                    done += found.len();
                }
                NodeType::Dir if !found.is_dir() => return differs("is not a folder"),
                NodeType::Symlink { .. }
                    if !found.is_symlink() || std::fs::read_link(&target)? != node.node_type.to_link() =>
                {
                    return differs("is not the link it was");
                }
                _ => {}
            }
        }
        let restored = count(folder)?;
        if restored != entries {
            return Ok(Some(Difference(format!("{restored} entries were restored instead of {entries}"))));
        }
        Ok(None)
    }

    /// Whether `file` consists of exactly the parts of `node`, each hashed: a part's id is the SHA-256 of its data.
    fn same_content(&self, node: &Node, file: &Path, mut progress: impl FnMut(u64)) -> Result<bool> {
        let mut input = File::open(file).with_context(|| format!("cannot read {}", file.display()))?;
        let mut done = 0;
        let mut part = Vec::new();
        for id in node.content.iter().flatten() {
            let length = u64::from(self.repository.get_index_entry(id).map_err(rustic)?.data_length());
            part.clear();
            input.by_ref().take(length).read_to_end(&mut part)?;
            if hex::encode(Sha256::digest(&part)) != id.to_hex().as_str() {
                return Ok(false);
            }
            done += length;
            progress(done);
        }
        Ok(input.read(&mut [0])? == 0)
    }
}

/// Files, folders and links under `folder`.
fn count(folder: &Path) -> Result<u64> {
    let mut entries = 0;
    for entry in std::fs::read_dir(folder)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        if kind.is_dir() {
            entries += count(&entry.path())?;
        }
        entries += u64::from(kind.is_dir() || kind.is_file() || kind.is_symlink());
    }
    Ok(entries)
}
