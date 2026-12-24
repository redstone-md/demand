//! ZIP archives made from the data directory, such as a modpack of a server's own files.

use std::io::{self, Read, Seek, Write};
use std::path::Path;

use cap_std::fs::Dir;
use demand_protocol::v1::{ArchivePaths, file_reply};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

use super::archive::{Limits, too_large};
use super::measure::{Measure, add};
use super::site::Site;
use super::{MAX_DEPTH, TOO_DEEP, unfinished};
use crate::servers::browse::{Outcome, explain};

/// Files that are compressed already; doing it again costs time and saves nothing.
const PACKED: [&str; 7] = ["jar", "zip", "png", "ogg", "jpg", "gz", "mp3"];

pub fn pack(root: &Path, dir: &Dir, request: &ArchivePaths) -> Outcome {
    let site = Site { dir };
    let target = site.entry(&request.to)?;
    let limits = Limits::new(request.max_bytes, 0);
    let mut size = Measure::default();
    let mut found = Vec::new();
    for entry in &request.entries {
        let source = site.entry(&entry.from)?;
        let Ok(meta) = dir.symlink_metadata(&source) else { continue };
        if meta.is_dir() {
            let folder = dir.open_dir(&source).map_err(|error| explain(&entry.from, error))?;
            add(&folder, &mut size, 0).map_err(|error| explain(&entry.from, error))?;
        } else if meta.is_file() {
            size.bytes += meta.len();
        }
        found.push((source, entry.name.trim_matches('/')));
    }
    if size.bytes > limits.bytes {
        return Err(too_large(&limits));
    }
    Site::room(root, size.bytes)?;

    let failed = |error| explain(&request.to, error);
    let temp = unfinished(&target, "part");
    site.make_parents(&target)?;
    site.clear(&temp).map_err(failed)?;
    let written = site.make_file(&temp).and_then(|file| {
        // The game may still write to a file, so what really goes in is counted too.
        let mut zip = Zip { writer: ZipWriter::new(io::BufWriter::new(file)), left: limits.bytes };
        for (source, name) in found {
            zip.put(dir, &source, name, 0)?;
        }
        zip.writer.finish()?.into_inner().map_err(|error| error.into_error())?;
        site.clear(&target)?;
        dir.rename(&temp, dir, &target)
    });
    written.map_err(|error| {
        let _ = site.clear(&temp);
        failed(error)
    })?;
    Ok(file_reply::Result::Done(true))
}

struct Zip<W: Write + Seek> {
    writer: ZipWriter<W>,
    left: u64,
}

impl<W: Write + Seek> Zip<W> {
    /// Adds a file, or a folder with everything in it. What is gone meanwhile is skipped.
    fn put(&mut self, dir: &Dir, from: &Path, name: &str, depth: usize) -> io::Result<()> {
        if depth > MAX_DEPTH {
            return Err(io::Error::other(TOO_DEEP));
        }
        let Ok(meta) = dir.symlink_metadata(from) else { return Ok(()) };
        if meta.is_dir() {
            let items = match dir.read_dir(from) {
                Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
                items => items?,
            };
            for item in items {
                let item = item?.file_name();
                // Names that are not UTF-8 cannot be told in an archive.
                let Some(inner) = item.to_str() else { continue };
                self.put(dir, &from.join(inner), &format!("{name}/{inner}"), depth + 1)?;
            }
            return Ok(());
        }
        if !meta.is_file() {
            return Ok(());
        }
        let source = match dir.open(from) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            opened => opened?,
        };
        let packed = from.extension().and_then(|extension| extension.to_str()).is_some_and(|e| PACKED.contains(&e));
        let method = if packed { CompressionMethod::Stored } else { CompressionMethod::Deflated };
        let options = SimpleFileOptions::default().compression_method(method).large_file(meta.len() >= 1 << 32);
        self.writer.start_file(name, options)?;
        let copied = io::copy(&mut source.take(self.left + 1), &mut self.writer)?;
        self.left = self.left.checked_sub(copied).ok_or_else(|| io::Error::other("the files grew too large"))?;
        Ok(())
    }
}
