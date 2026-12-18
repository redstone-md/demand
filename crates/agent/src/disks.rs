//! Which disk holds a path, for free-space reports.

use std::path::Path;

use sysinfo::{Disk, Disks};

/// The disk mounted at the longest prefix of `path`.
pub fn disk_of<'a>(disks: &'a Disks, path: &Path) -> Option<&'a Disk> {
    disks
        .iter()
        .filter(|disk| path.starts_with(disk.mount_point()))
        .max_by_key(|disk| disk.mount_point().as_os_str().len())
}
