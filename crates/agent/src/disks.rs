//! Which disk holds a path, for free-space reports.

use std::path::Path;

use demand_protocol::v1::DiskSpace;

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

/// Total and free space of the filesystem that holds `path`, or will hold it once it is created. Asked of the
/// filesystem itself: sysinfo leaves network shares out, and would answer with the disk they are mounted on.
#[cfg(unix)]
pub fn space(path: &Path) -> Option<DiskSpace> {
    use std::os::unix::ffi::OsStrExt;

    let existing = path.ancestors().find(|folder| folder.exists())?;
    let name = std::ffi::CString::new(existing.as_os_str().as_bytes()).ok()?;
    // SAFETY: `name` is a C string and `found` a zeroed statvfs, both alive for the call, which only fills `found`.
    let found = unsafe {
        let mut found: libc::statvfs = std::mem::zeroed();
        (libc::statvfs(name.as_ptr(), &mut found) == 0).then_some(found)?
    };
    let block = found.f_frsize as u64;
    Some(DiskSpace {
        total_bytes: (found.f_blocks as u64).saturating_mul(block),
        free_bytes: (found.f_bavail as u64).saturating_mul(block),
    })
}

#[cfg(not(unix))]
pub fn space(path: &Path) -> Option<DiskSpace> {
    let disks = Disks::new_with_refreshed_list().ok()?;
    let disk = disk_of(&disks, path)?;
    Some(DiskSpace { total_bytes: disk.total_space(), free_bytes: disk.available_space() })
}
