//! Restoring a snapshot over a stopped server's data directory. The snapshot goes into an empty folder next
//! to the data first; only a complete restore replaces the data, so a failure leaves it as it was.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use demand_backup_core::{Archive, Store};
use demand_protocol::v1::{RestoreSnapshot, SnapshotInfo};

use super::progress::Reporter;
use super::snapshot::info;

pub fn restore(store: Store, data: &Path, op: &RestoreSnapshot, reporter: &Reporter) -> Result<()> {
    anyhow::ensure!(store.exists()?, "this server has no snapshots yet");
    reporter.stage("prepare");
    let archive = Archive::open(store)?;
    let snapshot = archive.snapshot(&op.snapshot_id)?;
    let staging = sibling(data, "restoring");
    remove(&staging)?;
    std::fs::create_dir_all(&staging).context("cannot create the folder to restore into")?;
    if let Err(error) = archive.restore(&snapshot, &staging, || reporter.stage("restore")) {
        let _ = remove(&staging);
        return Err(error.context("the restore failed; the server's files were left as they were"));
    }
    swap(data, &staging)?;
    // Snapshots are taken of installed servers: on a new machine the installer must not run over the world.
    std::fs::write(data.with_extension("installed"), b"").context("cannot mark the restored server installed")
}

/// Every snapshot of the repository, newest first; none when it does not exist yet.
pub fn list(store: Store) -> Result<Vec<SnapshotInfo>> {
    Ok(store.snapshots()?.iter().map(|snapshot| info(snapshot, 0)).collect())
}

/// Puts `staging` in place of `data`; if that fails, the old data goes back.
fn swap(data: &Path, staging: &Path) -> Result<()> {
    let previous = sibling(data, "previous");
    remove(&previous)?;
    let had = data.exists();
    if had {
        std::fs::rename(data, &previous).context("cannot move the current files aside")?;
    }
    if let Err(error) = std::fs::rename(staging, data) {
        if had {
            std::fs::rename(&previous, data).context("cannot put the previous files back")?;
        }
        let _ = remove(staging);
        return Err(error).context("cannot put the restored files in place");
    }
    // The restore is in place; a leftover copy of the old files must not turn it into a failure.
    if had && let Err(error) = remove(&previous) {
        eprintln!("restore: {error:#}");
    }
    Ok(())
}

/// `<data>.<suffix>` beside the data folder; `with_extension` would cut a name that already has a dot.
pub(super) fn sibling(data: &Path, suffix: &str) -> PathBuf {
    let mut name = data.file_name().unwrap_or_default().to_os_string();
    name.push(format!(".{suffix}"));
    data.with_file_name(name)
}

pub(super) fn remove(path: &Path) -> Result<()> {
    match std::fs::remove_dir_all(path) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
            Err(error).with_context(|| format!("cannot remove {}", path.display()))
        }
        _ => Ok(()),
    }
}
