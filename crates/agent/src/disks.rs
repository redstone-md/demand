//! Which disk holds a path, for free-space reports.

use std::path::Path;

use sysinfo::{Disk, Disks};

/// The disk mounted at the longest prefix of `path`. Symlinks are resolved first, so `/backups` linked to
/// `/mnt/archive` reports the archive disk; a path that cannot be resolved, such as one not created yet, is
/// matched as given.
pub fn disk_of<'a>(disks: &'a Disks, path: &Path) -> Option<&'a Disk> {
    let path = path.canonicalize().unwrap_or_else(|_| path.to_owned());
    disks
        .iter()
        .filter(|disk| path.starts_with(disk.mount_point()))
        .max_by_key(|disk| disk.mount_point().as_os_str().len())
}
