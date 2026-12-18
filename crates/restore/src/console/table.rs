//! Snapshots as text: one line each with time, id, file count and size.

use indicatif::{HumanBytes, HumanCount};
use rustic_core::repofile::SnapshotFile;

/// The first eight hex digits, enough to name a snapshot to `--snapshot`.
pub fn short_id(snapshot: &SnapshotFile) -> String {
    snapshot.id.to_hex().chars().take(8).collect()
}

/// `2026-12-18 14:05  1a2b3c4d  1,204 files  3.1 GiB`.
pub fn describe(snapshot: &SnapshotFile) -> String {
    let summary = snapshot.summary.clone().unwrap_or_default();
    format!(
        "{}  {}  {:>9} files  {:>10}",
        snapshot.time.strftime("%Y-%m-%d %H:%M"),
        short_id(snapshot),
        HumanCount(summary.total_files_processed).to_string(),
        HumanBytes(summary.total_bytes_processed).to_string(),
    )
}

/// Every snapshot, newest first as given, with the newest marked.
pub fn snapshot_table(snapshots: &[SnapshotFile]) -> String {
    if snapshots.is_empty() {
        return "  no snapshots\n".to_owned();
    }
    snapshots
        .iter()
        .enumerate()
        .map(|(index, snapshot)| {
            let latest = if index == 0 { "  latest" } else { "" };
            format!("  {}{latest}\n", describe(snapshot))
        })
        .collect()
}
