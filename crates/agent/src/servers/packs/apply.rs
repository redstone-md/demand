//! Putting a pack in place of the one before: what nobody changed is replaced or removed, what the owner or the
//! game changed stays, and worlds are never touched.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, Read};
use std::path::Path;

use cap_std::fs::Dir;

use super::contents::{Archive, Contents, Item, Source, open};
use super::marker::Installed;
use crate::servers::browse::explain;
use crate::servers::digests::digest;
use crate::servers::trees::archive::broken;
use crate::servers::trees::site::Site;
use crate::servers::trees::unfinished;

/// Mods always follow the pack: a mix of versions does not start.
const MODS: &str = "mods/";
/// A folder with this file is a world.
const WORLD: &str = "level.dat";
/// What the panel appends to a mod the owner switched off.
const SWITCHED_OFF: &str = ".disabled";

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report {
    pub written: usize,
    pub removed: usize,
    /// Files with changes of the owner or the game, left as they are.
    pub kept: Vec<String>,
}

pub struct Change<'a> {
    pub site: Site<'a>,
    pub before: &'a Installed,
    /// Nothing of a pack is here yet, so files the installer made give way to the pack's.
    pub first: bool,
}

impl Change<'_> {
    pub fn apply(&self, contents: &mut Contents) -> Result<Report, String> {
        let mut report = Report::default();
        let worlds = self.worlds()?;
        let in_world = |path: &str| path.split_once('/').is_some_and(|(folder, _)| worlds.contains(folder));
        let mut archive = contents.archive.take();
        let mut uses = BTreeMap::new();
        for item in contents.items.values() {
            if let Source::Download(cached) = &item.source {
                *uses.entry(cached.clone()).or_insert(0) += 1;
            }
        }
        for (path, item) in &contents.items {
            if matches!(item.source, Source::Present) || in_world(path) {
                continue;
            }
            let target = self.site.entry(path)?;
            if self.site.exists(Path::new(&format!("{path}{SWITCHED_OFF}"))) {
                report.kept.push(format!("{path}{SWITCHED_OFF}"));
                continue;
            }
            match self.present(path) {
                Some(sha1) if sha1 == item.sha1 => continue,
                Some(sha1) if !self.gives_way(path, &sha1) => {
                    report.kept.push(path.clone());
                    continue;
                }
                None if self.site.exists(&target) => {
                    return Err(format!("{path} is in the way of a file of the pack; move it."));
                }
                _ => {}
            }
            let shared = matches!(&item.source, Source::Download(cached) if uses.get(cached) > Some(&1));
            self.write(path, &target, item, archive.as_mut(), shared)?;
            report.written += 1;
        }
        let old = self.before.files.iter().chain(&self.before.pending);
        for (path, _) in old.filter(|(path, _)| !contents.items.contains_key(*path) && !in_world(path)) {
            let Some(sha1) = self.present(path) else { continue };
            if self.before.owns(path, &sha1) {
                self.site.dir.remove_file(self.site.entry(path)?).map_err(|error| explain(path, error))?;
                report.removed += 1;
            } else {
                report.kept.push(path.clone());
            }
        }
        Ok(report)
    }

    fn gives_way(&self, path: &str, sha1: &str) -> bool {
        self.first || path.starts_with(MODS) || self.before.owns(path, sha1)
    }

    /// The digest of the regular file at `path`.
    pub fn present(&self, path: &str) -> Option<String> {
        let target = self.site.entry(path).ok()?;
        digest(open(self.site.dir, &target).ok()?).ok()
    }

    /// Top folders that hold a world.
    fn worlds(&self) -> Result<BTreeSet<String>, String> {
        let entries = self.site.dir.entries().map_err(|error| explain("The data directory", error))?;
        let names = entries.flatten().map(|entry| entry.file_name().to_string_lossy().into_owned());
        Ok(names.filter(|name| self.site.exists(&Path::new(name).join(WORLD))).collect())
    }

    /// A `shared` download is needed at another path too, so it is copied out of the cache.
    fn write(
        &self,
        path: &str,
        target: &Path,
        item: &Item,
        archive: Option<&mut Archive>,
        shared: bool,
    ) -> Result<(), String> {
        let failed = |error| explain(path, error);
        self.site.make_parents(target)?;
        match (&item.source, archive) {
            (Source::Download(cached), _) if !shared => {
                self.site.dir.rename(cached, self.site.dir, target).map_err(failed)
            }
            (Source::Download(cached), _) => self.fill(target, open(self.site.dir, cached)?).map_err(failed),
            (Source::Entry(index), Some(archive)) => {
                let entry = archive.by_index(*index).map_err(broken)?;
                let size = entry.size();
                // The digest was taken from the same archive, so only its stated size bounds the copy again.
                self.fill(target, entry.take(size)).map_err(failed)
            }
            _ => Ok(()),
        }
    }

    /// Writes the file beside its place first, so a cut-short copy never stands there.
    fn fill(&self, target: &Path, mut from: impl Read) -> io::Result<()> {
        let temp = unfinished(target, "part");
        self.site.clear(&temp)?;
        io::copy(&mut from, &mut self.site.make_file(&temp)?)?;
        self.site.dir.rename(&temp, self.site.dir, target)
    }
}

/// Runs `Change::apply` between two notes, so a cut-short change is finished by the next start.
pub fn replace(dir: &Dir, before: Installed, contents: &mut Contents, id: &str) -> Result<Report, String> {
    let first = before.files.is_empty();
    let files = contents.files();
    let mut pending = before.pending.clone();
    pending.extend(files.clone());
    let started = Installed {
        id: String::new(),
        loader: before.loader.clone(),
        files: before.files.clone(),
        pending,
        brought: before.brought.clone(),
    };
    started.write(dir)?;
    let report = Change { site: Site { dir }, before: &before, first }.apply(contents)?;
    Installed { id: id.to_owned(), loader: before.loader, files, ..Installed::default() }.write(dir)?;
    Ok(report)
}
