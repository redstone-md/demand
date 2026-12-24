//! Packs whose files the egg's installer brings, for sources that only offer a server's archive. The installer
//! writes down what it put in place, so the next pack can remove it like any other.

use std::io::Read;
use std::path::Path;

use super::apply::{Change, Report};
use super::contents::{Contents, reserved};
use super::download::open;
use super::marker::{Files, Installed};
use crate::servers::browse::explain;
use crate::servers::trees::site::Site;

/// One path a line, relative to the data directory.
const LIST: &str = ".demand/installer.files";
const MAX_LIST: u64 = 16 << 20;

/// Removes what the pack before left, and what an installer that was cut short brought.
pub fn prepare(root: &Path) -> Result<Report, String> {
    let dir = open(root)?;
    let site = Site { dir: &dir };
    let mut before = Installed::read(&dir);
    before.pending.extend(listed(&site)?);
    let started = Installed { id: String::new(), loader: String::new(), ..before.clone() };
    started.write(&dir)?;
    let report = Change { site: Site { dir: &dir }, before: &before, first: false }.apply(&mut Contents::default())?;
    Installed::default().write(&dir)?;
    site.clear(Path::new(LIST)).map_err(|error| explain(LIST, error))?;
    Ok(report)
}

pub fn adopt(root: &Path, id: String, loader: String) -> Result<(), String> {
    let dir = open(root)?;
    let site = Site { dir: &dir };
    let files = listed(&site)?;
    if files.is_empty() {
        return Err("The installer brought no files.".into());
    }
    Installed { id, loader, files, ..Installed::default() }.write(&dir)?;
    site.clear(Path::new(LIST)).map_err(|error| explain(LIST, error))
}

/// The files the installer names that are there, but not the loader's: the next one may use the same.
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
    let paths = text.lines().map(|line| line.trim_start_matches("./")).filter(|path| !reserved(Path::new(path)));
    Ok(paths.filter_map(|path| Some((path.to_owned(), change.present(path)?))).collect())
}
