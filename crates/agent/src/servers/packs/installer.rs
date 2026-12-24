//! Packs whose files the egg's installer brings, for sources that only offer a server's archive. The installer
//! writes down what it put in place, so the next pack can remove it like any other.

use std::io::Read;
use std::path::Path;

use cap_std::fs::Dir;

use super::apply::{Change, Report};
use super::contents::{Contents, reserved};
use super::download::open;
use super::marker::{FOLDER, Files, Installed};
use crate::servers::browse::explain;
use crate::servers::trees::site::Site;

/// One path a line, relative to the data directory.
const LIST: &str = ".demand/installer.files";
const MAX_LIST: u64 = 16 << 20;

/// Removes what the pack before left, and what an installer that was cut short brought.
pub fn prepare(root: &Path) -> Result<Report, String> {
    let dir = open(root)?;
    let mut before = noted(&dir)?;
    // The next installer leaves files alone that are there already, so these make way for its own.
    let brought = std::mem::take(&mut before.brought);
    before.files.extend(brought);
    let started = Installed { id: String::new(), loader: String::new(), ..before.clone() };
    started.write(&dir)?;
    let report = Change { site: Site { dir: &dir }, before: &before, first: false }.apply(&mut Contents::default())?;
    Installed::default().write(&dir)?;
    forget(&dir)?;
    Ok(report)
}

pub fn adopt(root: &Path, id: String, loader: String) -> Result<(), String> {
    let dir = open(root)?;
    let site = Site { dir: &dir };
    let (brought, files) = listed(&site)?.into_iter().partition(|(path, _)| reserved(Path::new(path)));
    Installed { id, loader, files, brought, ..Installed::default() }.write(&dir)?;
    forget(&dir)
}

/// What is installed, with the files of an installer that was cut short. A digest noted before stands: the file
/// may have been edited since.
pub fn noted(dir: &Dir) -> Result<Installed, String> {
    let mut installed = Installed::read(dir);
    for (path, sha1) in listed(&Site { dir })? {
        let known = if reserved(Path::new(&path)) { &mut installed.brought } else { &mut installed.pending };
        if !installed.files.contains_key(&path) {
            known.entry(path).or_insert(sha1);
        }
    }
    Ok(installed)
}

/// Drops the installer's list once everything in it is accounted for.
pub fn forget(dir: &Dir) -> Result<(), String> {
    Site { dir }.clear(Path::new(LIST)).map_err(|error| explain(LIST, error))
}

/// The files the installer names that are there.
fn listed(site: &Site) -> Result<Files, String> {
    let regular = site.dir.symlink_metadata(LIST).is_ok_and(|meta| meta.is_file() && meta.len() <= MAX_LIST);
    if !regular {
        return Ok(Files::new());
    }
    let mut text = String::new();
    let mut file = site.dir.open(LIST).map_err(|error| explain(LIST, error))?;
    file.read_to_string(&mut text).map_err(|error| explain(LIST, error))?;
    let nothing = Installed::default();
    let change = Change { site: Site { dir: site.dir }, before: &nothing, first: false };
    let paths = text.lines().map(|line| line.trim_start_matches("./")).filter(|path| !own(path));
    Ok(paths.filter_map(|path| Some((path.to_owned(), change.present(path)?))).collect())
}

/// Whether a path is the agent's.
fn own(path: &str) -> bool {
    path.split('/').next().is_none_or(|first| first.is_empty() || first.eq_ignore_ascii_case(FOLDER))
}
