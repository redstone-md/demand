//! Copies of files and folders.

use std::io;
use std::path::Path;

use cap_std::fs::Dir;
use demand_protocol::v1::{CopyPath, file_reply};

use super::measure::{Measure, add};
use super::site::Site;
use super::{MAX_DEPTH, TOO_DEEP, unfinished};
use crate::servers::browse::{Outcome, explain};

/// Copies under a temporary name first, so a half-made copy is never taken for a whole one.
pub fn copy(root: &Path, dir: &Dir, request: &CopyPath) -> Outcome {
    let site = Site { dir };
    let (from, to) = (request.from.as_str(), request.to.as_str());
    let (source, target) = (site.entry(from)?, site.entry(to)?);
    if target.starts_with(&source) {
        return Err(format!("{from} cannot be copied into itself"));
    }
    let meta = dir.symlink_metadata(&source).map_err(|error| explain(from, error))?;
    if site.exists(&target) {
        return Err(format!("{to} already exists"));
    }
    let mut size = Measure::default();
    if meta.is_dir() {
        let folder = dir.open_dir(&source).map_err(|error| explain(from, error))?;
        add(&folder, &mut size, 0).map_err(|error| explain(from, error))?;
    } else if meta.is_file() {
        size.bytes = meta.len();
    } else {
        return Err(format!("{from} is not a file or folder"));
    }
    Site::room(root, size.bytes)?;

    let temp = unfinished(&target, "part");
    site.make_parents(&target)?;
    site.clear(&temp).map_err(|error| explain(to, error))?;
    let copied = if meta.is_dir() { folder(&site, &source, &temp, 0) } else { file(&site, &source, &temp) };
    copied.and_then(|()| dir.rename(&temp, dir, &target)).map_err(|error| {
        let _ = site.clear(&temp);
        explain(to, error)
    })?;
    Ok(file_reply::Result::Done(true))
}

fn folder(site: &Site, from: &Path, to: &Path, depth: usize) -> io::Result<()> {
    if depth > MAX_DEPTH {
        return Err(io::Error::other(TOO_DEEP));
    }
    site.make_folder(to)?;
    for item in site.dir.read_dir(from)? {
        let name = item?.file_name();
        let (source, target) = (from.join(&name), to.join(&name));
        let meta = site.dir.symlink_metadata(&source)?;
        if meta.is_dir() {
            folder(site, &source, &target, depth + 1)?;
        } else if meta.is_file() {
            file(site, &source, &target)?;
        }
    }
    Ok(())
}

/// Keeps the time of the last change: it tells when a save was last played.
fn file(site: &Site, from: &Path, to: &Path) -> io::Result<()> {
    let mut source = site.dir.open(from)?.into_std();
    let mut target = site.make_file(to)?;
    io::copy(&mut source, &mut target)?;
    if let Ok(modified) = source.metadata()?.modified() {
        target.set_modified(modified)?;
    }
    Ok(())
}
