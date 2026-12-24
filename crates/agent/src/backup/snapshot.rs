//! Backing up a stopped server's data directory, then verifying the snapshot and applying retention.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use demand_backup_core::{SNAPSHOT_ROOT, Store, rustic};
use demand_protocol::v1::{SnapshotInfo, TakeSnapshot};
use rustic_core::repofile::SnapshotFile;
use rustic_core::{BackupOptions, Excludes, FileType, PathList, SnapshotOptions};

use super::progress::Reporter;
use super::{retention, room, verify};

/// Every agent writes the same host name, so the previous snapshot is found as the parent after a server
/// moves to another machine.
const HOST: &str = "demand";
/// Marks a snapshot of a crashed server.
const AFTER_CRASH: &str = "after-crash";

/// Backs up `data` unless it is known not to fit in the `free` space; `open` opens the repository, once for the backup and once more to verify what the storage
/// holds rather than what this process remembers.
pub fn take(
    open: &dyn Fn() -> Result<Store>,
    data: &Path,
    server_id: &str,
    op: &TakeSnapshot,
    free: Option<u64>,
    reporter: &Reporter,
) -> Result<SnapshotInfo> {
    anyhow::ensure!(data.is_dir(), "the server has no data on this machine yet");
    let store = open()?;
    let backend = store.backend.clone();
    reporter.stage("scan");
    if let Some(free) = free {
        // A repair may leave nothing to build on, and what it repairs may keep the snapshots from being read.
        let earlier = if store.exists()? && !op.repair { open()?.snapshots()? } else { Vec::new() };
        room::check(data, &earlier, free)?;
    }
    if op.repair {
        reporter.stage("repair");
        demand_backup_core::repair(open)?;
    }
    let repository = store.open_or_init()?;
    let before: HashSet<_> = backend.list(FileType::Pack).map_err(rustic)?.into_iter().collect();
    let repository = repository.to_indexed_ids().map_err(rustic)?;
    let mut options = SnapshotOptions::default().host(Some(HOST.to_owned())).label(Some(server_id.to_owned()));
    if op.after_crash {
        options = options.add_tags(AFTER_CRASH).map_err(rustic)?;
    }
    let snapshot = options.to_snapshot().map_err(rustic)?;
    let options = BackupOptions::default()
        .as_path(PathBuf::from(SNAPSHOT_ROOT))
        .excludes(Excludes::default().globs(excludes(data, &op.exclude)));
    reporter.stage("backup");
    let snapshot = repository
        .backup(&options, &PathList::from_iter([data]).sanitize().map_err(anyhow::Error::from)?, snapshot)
        .map_err(rustic)
        .context("the backup failed")?;
    reporter.stage("verify");
    drop(repository);
    let repository = open()?.open()?.to_indexed_ids().map_err(rustic)?;
    verify::snapshot(&repository, &backend, &snapshot, &before)?;
    reporter.stage("forget");
    let forgotten = retention::apply(&repository, op.keep_snapshots)?;
    Ok(info(&snapshot, forgotten))
}

/// rustic globs are overrides, where a pattern keeps a path and `!pattern` leaves it out. Patterns with a
/// slash are anchored at the data directory; others match a name at any depth, as in `.gitignore`.
fn excludes(data: &Path, patterns: &[String]) -> Vec<String> {
    patterns
        .iter()
        .map(|pattern| pattern.trim())
        .filter(|pattern| !pattern.is_empty())
        .map(|pattern| match pattern.trim_start_matches('/') {
            anchored if pattern.contains('/') => format!("!{}/{anchored}", data.display()),
            name => format!("!{name}"),
        })
        .collect()
}

/// Whether the snapshot was taken after a crash.
pub fn after_crash(snapshot: &SnapshotFile) -> bool {
    snapshot.tags.contains(AFTER_CRASH)
}

pub fn info(snapshot: &SnapshotFile, forgotten: u32) -> SnapshotInfo {
    let summary = snapshot.summary.clone().unwrap_or_default();
    SnapshotInfo {
        id: snapshot.id.to_hex().to_string(),
        time: snapshot.time.timestamp().as_second(),
        files: summary.total_files_processed,
        bytes: summary.total_bytes_processed,
        added_bytes: summary.data_added_packed,
        forgotten,
        after_crash: after_crash(snapshot),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn excludes_are_anchored_only_when_they_name_a_folder() {
        let data = Path::new("/srv/one");
        let patterns = vec!["logs/*.gz".to_owned(), "*.tmp".to_owned(), " ".to_owned()];
        assert_eq!(excludes(data, &patterns), ["!/srv/one/logs/*.gz", "!*.tmp"]);
    }
}
