//! Kept answers, one small file each. A folder rather than the database: they can always be asked again.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, SystemTime};

use bytes::Bytes;

/// Files kept at most, about 1 KB each; the oldest go first.
const MAX_FILES: usize = 8192;
/// Writes between two counts of the files.
const COUNT_EVERY: usize = 256;

pub struct Shelf {
    folder: PathBuf,
    writes: AtomicUsize,
}

impl Shelf {
    pub fn new(folder: PathBuf) -> Self {
        Self { folder, writes: AtomicUsize::new(0) }
    }

    /// A kept answer and its age. Keys are file names made of plain letters, digits, `-` and `_`.
    pub async fn get(&self, key: &str) -> Option<(Bytes, Duration)> {
        let path = self.folder.join(key);
        let written = tokio::fs::metadata(&path).await.ok()?.modified().ok()?;
        let bytes = tokio::fs::read(&path).await.ok()?;
        Some((bytes.into(), SystemTime::now().duration_since(written).unwrap_or_default()))
    }

    pub async fn put(&self, key: &str, bytes: &[u8]) -> std::io::Result<()> {
        tokio::fs::create_dir_all(&self.folder).await?;
        // Written under another name first, so a read never sees half a file.
        // The name is this write's own: two requests can bring the same head at once.
        let write = self.writes.fetch_add(1, Ordering::Relaxed);
        let part = self.folder.join(format!("{key}.{write}.part"));
        tokio::fs::write(&part, bytes).await?;
        tokio::fs::rename(&part, self.folder.join(key)).await?;
        if write.is_multiple_of(COUNT_EVERY) {
            let folder = self.folder.clone();
            tokio::task::spawn_blocking(move || trim(&folder, MAX_FILES)).await.map_err(std::io::Error::other)??;
        }
        Ok(())
    }
}

/// Removes the oldest files above `most`, and a quarter more, so the next writes need no trimming.
fn trim(folder: &Path, most: usize) -> std::io::Result<()> {
    let mut files: Vec<_> = std::fs::read_dir(folder)?
        .filter_map(|entry| {
            let entry = entry.ok()?;
            Some((entry.metadata().ok()?.modified().ok()?, entry.path()))
        })
        .collect();
    if files.len() <= most {
        return Ok(());
    }
    files.sort_unstable();
    for (_, path) in &files[..files.len() - most * 3 / 4] {
        let _ = std::fs::remove_file(path);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_full_folder_loses_its_oldest_files() {
        let folder = std::env::temp_dir().join(format!("demand-shelf-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&folder).unwrap();
        for index in 0..9u64 {
            let file = std::fs::File::create(folder.join(index.to_string())).unwrap();
            file.set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(index)).unwrap();
        }
        trim(&folder, 8).unwrap();
        let mut left: Vec<_> = std::fs::read_dir(&folder).unwrap().map(|entry| entry.unwrap().file_name()).collect();
        left.sort();
        assert_eq!(left, ["3", "4", "5", "6", "7", "8"]);
        std::fs::remove_dir_all(folder).unwrap();
    }
}
