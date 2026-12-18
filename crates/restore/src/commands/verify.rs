//! Checking a restore against its snapshot by counting what landed on disk.

use std::path::Path;

use anyhow::{Context, Result};
use demand_backup_core::Totals;
use walkdir::WalkDir;

/// Regular files under `folder` and their bytes; symlinks are not followed, as the snapshot does not count
/// them as files either.
pub fn folder_totals(folder: &Path) -> Result<Totals> {
    let mut totals = Totals::default();
    for entry in WalkDir::new(folder) {
        let entry = entry.context("cannot read the restored files")?;
        if entry.file_type().is_file() {
            totals.files += 1;
            totals.bytes += entry.metadata().context("cannot read the restored files")?.len();
        }
    }
    Ok(totals)
}
