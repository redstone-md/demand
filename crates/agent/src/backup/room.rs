//! Whether a snapshot fits in the storage, checked before anything is written: a repository that fills the disk
//! halfway leaves packs no snapshot uses and nothing restorable.

use std::path::Path;
use std::time::SystemTime;

use anyhow::{Result, bail};
use demand_protocol::v1::{BackupRepository, TakeSnapshot};
use rustic_core::repofile::SnapshotFile;

use super::repository;

const MIB: f64 = (1u64 << 20) as f64;

/// The free space known for the storage: what its API told the control plane, or the disk of a local folder.
pub fn free(op: &TakeSnapshot, repository: &BackupRepository) -> Option<u64> {
    op.free_bytes.or_else(|| repository::space(repository).map(|space| space.free_bytes))
}

/// Refuses a snapshot of `data` that may not fit in `free` bytes; `earlier` are the repository's snapshots,
/// newest first.
pub fn check(data: &Path, earlier: &[SnapshotFile], free: u64) -> Result<()> {
    let since = earlier.first().map(|snapshot| SystemTime::from(snapshot.time.timestamp()));
    let growths: Vec<u64> = earlier
        .iter()
        .map(|snapshot| snapshot.summary.as_ref().map_or(0, |summary| summary.data_added_packed))
        .collect();
    let needed = expected(changed(data, since)?, &growths);
    if needed > free {
        let (needed, free) = (size(needed), size(free));
        bail!("not enough space in the storage: this backup may need {needed} and {free} is free");
    }
    Ok(())
}

/// Free space a trial restore leaves on the disk, which running games and starts share with it.
const SPARE: u64 = 1 << 30;

/// Whether `free` bytes of a machine's disk take a trial copy of `bytes`; if not, how many it needs.
pub fn for_trial(bytes: u64, free: u64) -> std::result::Result<(), u64> {
    let needed = bytes.saturating_add(SPARE);
    if needed > free { Err(needed) } else { Ok(()) }
}

/// The most a snapshot is expected to add. `changed` files bound it, but only parts of a changed file are new,
/// so the largest of the earlier `growths` (newest first) is used when smaller. The oldest one does not count:
/// it is usually the first backup, which held everything.
fn expected(changed: u64, growths: &[u64]) -> u64 {
    let known = growths.split_last().and_then(|(_, later)| later.iter().max());
    known.map_or(changed, |growth| changed.min(*growth))
}

fn size(bytes: u64) -> String {
    let mib = bytes as f64 / MIB;
    if mib < 1024.0 { format!("{mib:.1} MiB") } else { format!("{:.1} GiB", mib / 1024.0) }
}

/// The size of the files under `folder` changed after `since`, or of all of them.
fn changed(folder: &Path, since: Option<SystemTime>) -> Result<u64> {
    let mut bytes = 0;
    for entry in std::fs::read_dir(folder)? {
        let entry = entry?;
        // Of the entry itself: links are saved as links.
        let found = entry.metadata()?;
        if found.is_dir() {
            bytes += changed(&entry.path(), since)?;
        } else if found.is_file() && since.is_none_or(|since| found.modified().is_ok_and(|at| at > since)) {
            bytes += found.len();
        }
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_trial_copy_leaves_a_gibibyte_free() {
        assert_eq!(for_trial(100, SPARE + 100), Ok(()));
        assert_eq!(for_trial(101, SPARE + 100), Err(SPARE + 101));
    }

    #[test]
    fn a_first_backup_needs_everything_and_later_ones_what_they_usually_add() {
        assert_eq!(expected(5000, &[]), 5000);
        assert_eq!(expected(300, &[5000]), 300, "one snapshot held everything and says nothing of growth");
        assert_eq!(expected(4000, &[50, 80, 5000]), 80);
        assert_eq!(expected(10, &[50, 80, 5000]), 10);
    }
}
