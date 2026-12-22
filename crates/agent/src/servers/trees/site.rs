//! The data directory as the place where the agent, running as root, creates entries for the game.

use std::io;
use std::path::{Path, PathBuf};

use cap_std::fs::{Dir, OpenOptions};

use crate::servers::browse::{entry, explain, give_to_game};

/// The data directory and what creating entries in it needs.
pub struct Site<'a> {
    pub dir: &'a Dir,
}

impl Site<'_> {
    /// A path of an entry below the data directory whose folders are no links.
    pub fn entry(&self, path: &str) -> Result<PathBuf, String> {
        let relative = entry(path)?;
        for folder in relative.ancestors().skip(1).filter(|folder| !folder.as_os_str().is_empty()) {
            if self.dir.symlink_metadata(folder).is_ok_and(|meta| meta.is_symlink()) {
                return Err(format!("{path} goes through a link"));
            }
        }
        Ok(relative)
    }

    pub fn exists(&self, path: &Path) -> bool {
        self.dir.symlink_metadata(path).is_ok()
    }

    /// Creates the missing folders above `path` and returns them, the outermost first.
    pub fn make_parents(&self, path: &Path) -> Result<Vec<PathBuf>, String> {
        let above = path.ancestors().skip(1).filter(|folder| !folder.as_os_str().is_empty());
        let mut missing: Vec<PathBuf> = above.take_while(|folder| !self.exists(folder)).map(Path::to_owned).collect();
        missing.reverse();
        for folder in &missing {
            self.make_folder(folder).map_err(|error| explain(&folder.to_string_lossy(), error))?;
        }
        Ok(missing)
    }

    pub fn make_folder(&self, path: &Path) -> io::Result<()> {
        self.dir.create_dir(path)?;
        give_to_game(self.dir, &self.dir.open(path)?.into_std())
    }

    /// A new file; an entry already there is an error, so a planted link is never written through.
    pub fn make_file(&self, path: &Path) -> io::Result<std::fs::File> {
        let file = self.dir.open_with(path, OpenOptions::new().write(true).create_new(true))?.into_std();
        give_to_game(self.dir, &file)?;
        Ok(file)
    }

    /// Removes an entry with everything in it, if it is there.
    pub fn clear(&self, path: &Path) -> io::Result<()> {
        match self.dir.symlink_metadata(path) {
            Ok(meta) if meta.is_dir() => self.dir.remove_dir_all(path),
            Ok(_) => self.dir.remove_file(path),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(error),
        }
    }

    /// Free bytes on the disk of the server whose data is in `root`; `None` when the system does not say.
    pub fn free(root: &Path) -> Option<u64> {
        demand_agent::disks::space(root).map(|space| space.free_bytes)
    }

    /// Refuses to write `bytes` when they may not fit; some room is left for the servers that run.
    pub fn room(root: &Path, bytes: u64) -> Result<(), String> {
        const SPARE: u64 = 64 << 20;
        match Self::free(root) {
            Some(free) if free < bytes.saturating_add(SPARE) => {
                let mib = |bytes: u64| bytes.div_ceil(1 << 20);
                Err(format!("The disk has no room: {} MiB needed, {} MiB free.", mib(bytes), mib(free)))
            }
            _ => Ok(()),
        }
    }
}
