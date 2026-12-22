//! Puts a complete copy together from the files that arrived and those the earlier copy already had. The tree
//! is new and only the agent writes to it; links come last, so nothing is ever created through one.

use std::io;
use std::os::fd::AsRawFd;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{MetadataExt, PermissionsExt, fchown};
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result};
use cap_std::ambient_authority;
use cap_std::fs::Dir;
use demand_protocol::v1::{TransferEntry, TransferKind};

use super::hashes::Hashes;
use super::stage::Stage;
use super::tree::{open_file, path_of};

/// Where a file's content comes from.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Have {
    Nothing,
    /// It arrived and waits in the stage.
    Part,
    /// The earlier copy has the same file.
    Earlier,
}

/// Builds `tree` from `entries`, each with where it is; remembers the hashes of its files in `hashes`.
pub(super) fn assemble(
    tree: &Path,
    entries: &[TransferEntry],
    have: &[Have],
    stage: &Stage,
    earlier: Option<&Dir>,
    hashes: &mut Hashes,
) -> Result<()> {
    std::fs::create_dir_all(tree)?;
    let tree = Dir::open_ambient_dir(tree, ambient_authority())?;
    for (entry, have) in entries.iter().zip(have) {
        let path = path_of(entry)?;
        let made = match entry.kind() {
            TransferKind::Folder => tree.create_dir(&path).map_err(Into::into),
            TransferKind::File => file(&tree, &path, entry, *have, stage, earlier, hashes),
            _ => Ok(()),
        };
        made.with_context(|| format!("cannot keep {}", path.display()))?;
    }
    for entry in entries.iter().filter(|entry| entry.kind() == TransferKind::Link) {
        let path = path_of(entry)?;
        link(&tree, &path, entry).with_context(|| format!("cannot keep {}", path.display()))?;
    }
    // Last and from the inside out: what is created in a folder changes the folder's time.
    for entry in entries.iter().rev().filter(|entry| entry.kind() == TransferKind::Folder) {
        describe(&tree.open(path_of(entry)?)?.into_std(), entry)?;
    }
    settle(&tree)
}

fn file(
    tree: &Dir,
    path: &Path,
    entry: &TransferEntry,
    have: Have,
    stage: &Stage,
    earlier: Option<&Dir>,
    hashes: &mut Hashes,
) -> Result<()> {
    match (have, earlier) {
        (Have::Part, _) => stage.parts.rename(Stage::name(&entry.path), tree, path)?,
        (Have::Earlier, Some(earlier)) => {
            // Shared, not copied: the earlier copy goes as soon as this one is complete.
            if earlier.hard_link(path, tree, path).is_err() {
                earlier.copy(path, tree, path)?;
            }
        }
        // It vanished while the server ran.
        _ => return Ok(()),
    }
    let file = open_file(tree, path)?.context("it vanished")?.into_std();
    describe(&file, entry)?;
    let file = cap_std::fs::File::from_std(file);
    hashes.trust(&entry.path, &file.metadata()?, entry.sha256.clone());
    Ok(())
}

/// Gives a file or folder its owner, permissions and time, changing only what differs.
fn describe(file: &std::fs::File, entry: &TransferEntry) -> io::Result<()> {
    let meta = file.metadata()?;
    if (meta.uid(), meta.gid()) != (entry.uid, entry.gid) {
        fchown(file, Some(entry.uid), Some(entry.gid))?;
    }
    if meta.mode() & 0o7777 != entry.mode {
        file.set_permissions(std::fs::Permissions::from_mode(entry.mode & 0o1777))?;
    }
    file.set_modified(time(entry.modified_ns))
}

fn time(nanoseconds: i64) -> SystemTime {
    let span = Duration::from_nanos(nanoseconds.unsigned_abs());
    if nanoseconds < 0 { UNIX_EPOCH - span } else { UNIX_EPOCH + span }
}

fn link(tree: &Dir, path: &Path, entry: &TransferEntry) -> Result<()> {
    let target = Path::new(std::ffi::OsStr::from_bytes(&entry.link));
    tree.symlink_contents(target, path)?;
    let name = path.file_name().context("it has no name")?;
    let name = std::ffi::CString::new(name.as_bytes())?;
    let parent = path.parent().filter(|parent| !parent.as_os_str().is_empty());
    let folder = tree.open_dir(parent.unwrap_or(Path::new(".")))?;
    // SAFETY: the descriptor and the C string live through the call, which changes the link itself.
    let changed =
        unsafe { libc::fchownat(folder.as_raw_fd(), name.as_ptr(), entry.uid, entry.gid, libc::AT_SYMLINK_NOFOLLOW) };
    if changed != 0 { Err(io::Error::last_os_error().into()) } else { Ok(()) }
}

/// Waits until the copy is on the disk: the other machine may delete its own next.
fn settle(tree: &Dir) -> Result<()> {
    // Opened again for reading: a `Dir` may hold a descriptor that only names the folder.
    let folder = tree.open(".")?;
    // SAFETY: the descriptor is open for the call.
    if unsafe { libc::syncfs(folder.as_raw_fd()) } != 0 {
        return Err(io::Error::last_os_error()).context("cannot write the copy to the disk");
    }
    Ok(())
}
