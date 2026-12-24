//! The last step of an `.mrpack` made of a server: its index goes into the archive the machine sent.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};

use zip::result::ZipResult;
use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

use crate::packs::domain::INDEX;

const PLAYERS: &str = "client-overrides/";

/// Adds the index to the ZIP at `part`, which is made when it is missing, and the players' own files of the pack
/// at `base`.
pub async fn finish_pack(part: PathBuf, base: Option<PathBuf>, index: String) -> Result<(), String> {
    let done = tokio::task::spawn_blocking(move || finish(&part, base.as_deref(), &index));
    done.await.ok().and_then(Result::ok).ok_or_else(|| "The pack could not be put together.".to_owned())
}

fn finish(part: &Path, base: Option<&Path>, index: &str) -> ZipResult<()> {
    if let Some(folder) = part.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let mut zip = if part.exists() {
        ZipWriter::new_append(OpenOptions::new().read(true).write(true).open(part)?)?
    } else {
        ZipWriter::new(std::fs::File::create(part)?)
    };
    if let Some(base) = base {
        let mut base = ZipArchive::new(std::fs::File::open(base)?)?;
        for at in 0..base.len() {
            let entry = base.by_index_raw(at)?;
            if entry.name()?.starts_with(PLAYERS) && !entry.is_dir() {
                zip.raw_copy_file(entry)?;
            }
        }
    }
    zip.start_file(INDEX, SimpleFileOptions::default())?;
    zip.write_all(index.as_bytes())?;
    zip.finish()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::read_local;
    use super::*;

    #[tokio::test]
    async fn an_index_joins_the_servers_files_and_the_players_own() {
        let folder = tempfile::tempdir().unwrap();
        let zip = |name: &str, files: &[&str]| {
            let path = folder.path().join(name);
            let mut zip = ZipWriter::new(std::fs::File::create(&path).unwrap());
            for file in files {
                zip.start_file(*file, SimpleFileOptions::default()).unwrap();
                zip.write_all(b"x").unwrap();
            }
            zip.finish().unwrap();
            path
        };
        let base = zip("base", &["client-overrides/config/map.txt", "overrides/old", INDEX]);
        let part = zip("part", &["overrides/config/new"]);
        finish_pack(part.clone(), Some(base), "{}".into()).await.unwrap();
        let listing = read_local(part, INDEX).await.unwrap();
        assert_eq!(listing.text.as_deref(), Some("{}"));
        assert_eq!(listing.entries.len(), 3);
        assert!(listing.entries.iter().any(|entry| entry == "client-overrides/config/map.txt"));

        let bare = folder.path().join("parts/bare");
        finish_pack(bare.clone(), None, "{}".into()).await.unwrap();
        assert_eq!(read_local(bare, INDEX).await.unwrap().entries, [INDEX]);
    }
}
