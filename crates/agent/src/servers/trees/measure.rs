//! Sizes and ages of files and folders.

use std::io;

use cap_std::fs::Dir;
use demand_protocol::v1::{PathSize, PathSizes, file_reply};

use super::site::Site;
use super::{MAX_DEPTH, TOO_DEEP};
use crate::servers::browse::{Outcome, modified};

const MAX_PATHS: usize = 500;

/// What a file or folder holds. Links count as nothing: they are not followed.
#[derive(Default)]
pub struct Measure {
    pub bytes: u64,
    /// Unix seconds of the newest file.
    pub modified: u64,
}

pub fn measure(dir: &Dir, paths: &[String]) -> Outcome {
    if paths.len() > MAX_PATHS {
        return Err(format!("At most {MAX_PATHS} entries can be measured at once."));
    }
    let site = Site { dir };
    let mut sizes = Vec::with_capacity(paths.len());
    for path in paths {
        let relative = site.entry(path)?;
        let Ok(meta) = dir.symlink_metadata(&relative) else { continue };
        let mut found = Measure::default();
        if meta.is_dir() {
            // The folder itself: a world of an empty folder still has an age.
            found.modified = modified(&meta);
            if let Ok(folder) = dir.open_dir(&relative) {
                let mut inside = Measure::default();
                add(&folder, &mut inside, 0).map_err(|error| format!("{path}: {error}"))?;
                found.bytes = inside.bytes;
                found.modified = if inside.modified == 0 { found.modified } else { inside.modified };
            }
        } else if meta.is_file() {
            found = Measure { bytes: meta.len(), modified: modified(&meta) };
        }
        sizes.push(PathSize { path: path.clone(), bytes: found.bytes, modified: found.modified });
    }
    Ok(file_reply::Result::Sizes(PathSizes { paths: sizes }))
}

/// Adds everything in `folder`. The game may delete files meanwhile, so one that is gone is skipped.
pub fn add(folder: &Dir, total: &mut Measure, depth: usize) -> io::Result<()> {
    if depth > MAX_DEPTH {
        return Err(io::Error::other(TOO_DEEP));
    }
    for item in folder.entries()? {
        let name = item?.file_name();
        let Ok(meta) = folder.symlink_metadata(&name) else { continue };
        if meta.is_dir() {
            if let Ok(inner) = folder.open_dir(&name) {
                add(&inner, total, depth + 1)?;
            }
        } else if meta.is_file() {
            total.bytes += meta.len();
            total.modified = total.modified.max(modified(&meta));
        }
    }
    Ok(())
}
