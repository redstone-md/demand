//! The files, folders and links of a data directory, as a list the other machine can rebuild.

use std::collections::HashSet;
use std::ffi::OsStr;
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::path::{Component, Path, PathBuf};

use anyhow::{Context, Result, bail};
use cap_std::fs::{Dir, File, Metadata, MetadataExt, OpenOptions, OpenOptionsExt};
use demand_protocol::v1::{TransferEntry, TransferKind};
use globset::{Glob, GlobSet, GlobSetBuilder};

use super::MAX_ENTRIES;
use super::hashes::modified_ns;

/// Linux allows no longer ones.
const MAX_PATH: usize = 4096;
/// Permissions that travel: a copy never carries set-user or set-group bits, which would run as the owner.
const MODES: u32 = 0o1777;

/// Matches the paths left out of a copy.
pub(super) fn excluded(patterns: &[String]) -> Result<GlobSet> {
    let mut set = GlobSetBuilder::new();
    for pattern in patterns {
        set.add(Glob::new(pattern).with_context(|| format!("{pattern} is not a pattern"))?);
    }
    Ok(set.build()?)
}

/// Everything below `root`, parents before what they hold. Sockets, pipes and devices are left out, and so is
/// what vanishes meanwhile.
pub(super) fn walk(root: &Dir, exclude: &GlobSet) -> Result<Vec<TransferEntry>> {
    let mut entries = Vec::new();
    folder(root, Path::new(""), exclude, &mut entries)?;
    Ok(entries)
}

fn folder(dir: &Dir, at: &Path, exclude: &GlobSet, entries: &mut Vec<TransferEntry>) -> Result<()> {
    let listed = dir.entries().with_context(|| format!("cannot read {}", at.display()))?;
    for item in listed {
        let name = item?.file_name();
        let path = at.join(&name);
        if exclude.is_match(&path) {
            continue;
        }
        let Some(meta) = present(dir.symlink_metadata(&name))? else { continue };
        if entries.len() >= MAX_ENTRIES {
            bail!("the server has more than {MAX_ENTRIES} files");
        }
        let kind = meta.file_type();
        if kind.is_symlink() {
            let Some(link) = present(dir.read_link_contents(&name))? else { continue };
            let link = link.as_os_str().as_bytes().to_vec();
            entries.push(TransferEntry { link, size: 0, ..entry(&path, TransferKind::Link, &meta) });
        } else if kind.is_file() {
            entries.push(entry(&path, TransferKind::File, &meta));
        } else if kind.is_dir() {
            let Some(inner) = present(dir.open_dir(&name))? else { continue };
            entries.push(TransferEntry { size: 0, ..entry(&path, TransferKind::Folder, &meta) });
            folder(&inner, &path, exclude, entries)?;
        }
    }
    Ok(())
}

fn entry(path: &Path, kind: TransferKind, meta: &Metadata) -> TransferEntry {
    TransferEntry {
        path: path.as_os_str().as_bytes().to_vec(),
        kind: kind.into(),
        mode: meta.mode() & MODES,
        uid: meta.uid(),
        gid: meta.gid(),
        size: meta.len(),
        modified_ns: modified_ns(meta),
        ..TransferEntry::default()
    }
}

/// Opens a regular file for reading; `None` when it is gone or is something else by now. Never waits on a pipe
/// and never goes through a link at its end.
pub(super) fn open_file(root: &Dir, path: &Path) -> Result<Option<File>> {
    let mut options = OpenOptions::new();
    options.read(true).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    let file = match root.open_with(path, &options) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        // What O_NOFOLLOW answers for a link.
        Err(error) if error.raw_os_error() == Some(libc::ELOOP) => return Ok(None),
        Err(error) => return Err(error).with_context(|| format!("cannot read {}", path.display())),
    };
    Ok(file.metadata()?.is_file().then_some(file))
}

fn present<T>(result: io::Result<T>) -> Result<Option<T>> {
    match result {
        Ok(found) => Ok(Some(found)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.into()),
    }
}

/// The path of a received entry, checked: relative and with plain parts only.
pub(super) fn path_of(entry: &TransferEntry) -> Result<PathBuf> {
    let path = Path::new(OsStr::from_bytes(&entry.path));
    let plain = !entry.path.is_empty()
        && entry.path.len() <= MAX_PATH
        && !entry.path.contains(&0)
        && path.components().all(|part| matches!(part, Component::Normal(_)));
    if !plain {
        bail!("the other machine sent a path outside the server's files");
    }
    // Rebuilt from its parts, so `a//b` and `a/b` cannot be two entries.
    Ok(path.components().collect())
}

/// Checks a received list: plain paths, none twice, and every parent a folder listed before.
pub(super) fn check(entries: &[TransferEntry]) -> Result<()> {
    let mut seen = HashSet::new();
    let mut folders = HashSet::from([PathBuf::new()]);
    for entry in entries {
        let path = path_of(entry)?;
        if path.as_os_str().as_bytes() != entry.path || !seen.insert(path.clone()) {
            bail!("the other machine sent a path twice");
        }
        if !path.parent().is_some_and(|parent| folders.contains(parent)) {
            bail!("the other machine sent a path without its folder");
        }
        match entry.kind() {
            TransferKind::Folder => {
                folders.insert(path);
            }
            TransferKind::File | TransferKind::Link => {}
            TransferKind::Unspecified => bail!("the other machine sent something this agent does not know"),
        }
    }
    Ok(())
}
