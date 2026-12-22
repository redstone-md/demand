//! Moves of several files and folders, all of them or none.

use std::path::{Path, PathBuf};

use cap_std::fs::Dir;
use demand_protocol::v1::{MovePaths, file_reply};

use super::site::Site;
use crate::servers::browse::{Outcome, explain};

/// A save is a handful of folders; this only bounds a misbehaving control plane.
const MAX_MOVES: usize = 500;

/// What was done so far, to undo when a later step fails.
#[derive(Default)]
struct Done {
    moved: Vec<(PathBuf, PathBuf)>,
    made: Vec<PathBuf>,
}

pub fn move_all(dir: &Dir, request: &MovePaths) -> Outcome {
    if request.moves.len() > MAX_MOVES {
        return Err(format!("At most {MAX_MOVES} entries can be moved at once."));
    }
    let site = Site { dir };
    let mut done = Done::default();
    for step in &request.moves {
        if let Err(message) = one(&site, &step.from, &step.to, request.skip_missing, &mut done) {
            return Err(undo(dir, done, message));
        }
    }
    Ok(file_reply::Result::Done(true))
}

fn one(site: &Site, from: &str, to: &str, skip_missing: bool, done: &mut Done) -> Result<(), String> {
    let (source, target) = (site.entry(from)?, site.entry(to)?);
    if !site.exists(&source) {
        return if skip_missing { Ok(()) } else { Err(format!("{from} does not exist")) };
    }
    if site.exists(&target) {
        return Err(format!("{to} already exists"));
    }
    done.made.extend(site.make_parents(&target)?);
    site.dir.rename(&source, site.dir, &target).map_err(|error| explain(to, error))?;
    done.moved.push((source, target));
    Ok(())
}

/// Puts everything back, last step first, and returns the message for the user.
fn undo(dir: &Dir, done: Done, message: String) -> String {
    let mut stuck = Vec::new();
    for (source, target) in done.moved.iter().rev() {
        if dir.rename(target, dir, source).is_err() {
            stuck.push(target.display().to_string());
        }
    }
    // Only folders made here and still empty go.
    for folder in done.made.iter().rev() {
        let _ = dir.remove_dir(Path::new(folder));
    }
    match stuck.is_empty() {
        true => message,
        false => format!("{message}; these stayed where they were moved: {}", stuck.join(", ")),
    }
}
