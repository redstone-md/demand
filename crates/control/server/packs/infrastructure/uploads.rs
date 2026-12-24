//! Packs people upload, on this instance's disk. They arrive in parts, and a finished one is named by its SHA-512.

use std::collections::HashSet;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use sha2::{Digest, Sha512};
use tokio::fs;
use tokio::io::AsyncWriteExt;
use voltrs::{Error, Result, log};

use crate::app::ResultExt;

/// The largest pack accepted.
pub const MAX_PACK: u64 = 1 << 30;
/// How long an upload that no server uses stays, finished or not.
const GRACE: Duration = Duration::from_secs(24 * 3600);
/// All packs no server uses take at most this much; the oldest go first.
const MAX_UNUSED: u64 = 8 << 30;
const BROKEN_OFF: &str = "The upload was interrupted; start it again.";

pub struct Uploads {
    root: PathBuf,
}

impl Uploads {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    fn files(&self) -> PathBuf {
        self.root.join("files")
    }

    fn parts(&self) -> PathBuf {
        self.root.join("parts")
    }

    /// Each account sends one pack at a time.
    pub fn part(&self, user_id: &str, upload: &str) -> Result<PathBuf> {
        let plain = |id: &str| !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
        if !plain(user_id) || upload.len() != 32 || !upload.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(Error::bad_request(BROKEN_OFF));
        }
        Ok(self.parts().join(format!("{user_id}_{upload}")))
    }

    /// Adds to an upload that has `offset` bytes so far.
    pub async fn append(&self, user_id: &str, upload: &str, offset: u64, content: &[u8]) -> Result<()> {
        let path = self.part(user_id, upload)?;
        if offset + content.len() as u64 > MAX_PACK {
            let _ = fs::remove_file(&path).await;
            return Err(Error::bad_request("The file is too large."));
        }
        if offset == 0 {
            fs::create_dir_all(self.parts()).await.or_internal("cannot create the folder for uploads")?;
            self.drop_parts(user_id).await;
        } else if fs::metadata(&path).await.map_or(0, |meta| meta.len()) != offset {
            return Err(Error::bad_request(BROKEN_OFF));
        }
        let file = fs::OpenOptions::new().create(offset == 0).append(true).open(&path).await;
        let mut file = file.or_internal("cannot keep the upload")?;
        file.write_all(content).await.or_internal("cannot keep the upload")?;
        file.flush().await.or_internal("cannot keep the upload")
    }

    /// Drops one unfinished upload; another the account has started since stays.
    pub async fn discard(&self, user_id: &str, upload: &str) -> Result<()> {
        let _ = fs::remove_file(self.part(user_id, upload)?).await;
        Ok(())
    }

    /// Drops what the account has sent of any pack.
    async fn drop_parts(&self, user_id: &str) {
        let Ok(mut parts) = fs::read_dir(self.parts()).await else { return };
        while let Ok(Some(part)) = parts.next_entry().await {
            if part.file_name().to_string_lossy().starts_with(&format!("{user_id}_")) {
                let _ = fs::remove_file(part.path()).await;
            }
        }
    }

    /// Keeps a finished upload; returns its SHA-512.
    pub async fn keep(&self, part: PathBuf) -> Result<String> {
        let files = self.files();
        let kept = tokio::task::spawn_blocking(move || {
            let sha512 = digest(&part)?;
            std::fs::create_dir_all(&files)?;
            std::fs::rename(&part, files.join(&sha512))?;
            Ok::<_, io::Error>(sha512)
        });
        kept.await.or_internal("the upload was not kept")?.or_internal("cannot keep the upload")
    }

    pub fn path(&self, sha512: &str) -> Option<PathBuf> {
        let named = sha512.len() == 128 && sha512.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
        named.then(|| self.files().join(sha512)).filter(|path| path.is_file())
    }

    /// Deletes uploads that were given up and packs no server uses any more.
    pub async fn tidy(&self, used: HashSet<String>) {
        let (parts, files) = (self.parts(), self.files());
        let done = tokio::task::spawn_blocking(move || {
            clear(&parts, &HashSet::new())?;
            clear(&files, &used)
        });
        if let Ok(Err(error)) = done.await {
            log::warn(&format!("uploaded packs were not tidied: {error}"));
        }
    }
}

fn digest(path: &Path) -> io::Result<String> {
    let mut file = std::fs::File::open(path)?;
    let (mut hasher, mut buffer) = (Sha512::new(), vec![0; 256 * 1024]);
    loop {
        match file.read(&mut buffer)? {
            0 => return Ok(hex::encode(hasher.finalize())),
            read => hasher.update(&buffer[..read]),
        }
    }
}

fn clear(folder: &Path, used: &HashSet<String>) -> io::Result<()> {
    let entries = match std::fs::read_dir(folder) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        entries => entries?,
    };
    let mut unused = Vec::new();
    for entry in entries {
        let entry = entry?;
        if !used.contains(entry.file_name().to_string_lossy().as_ref()) {
            let meta = entry.metadata()?;
            let age = SystemTime::now().duration_since(meta.modified()?).unwrap_or_default();
            unused.push((age, meta.len(), entry.path()));
        }
    }
    unused.sort();
    let mut kept = 0;
    for (age, size, path) in unused {
        kept += size;
        if age > GRACE || kept > MAX_UNUSED {
            std::fs::remove_file(path)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "0123456789abcdef0123456789abcdef";

    #[tokio::test]
    async fn parts_become_one_file_that_stays_while_it_is_used() {
        let root = tempfile::tempdir().unwrap();
        let uploads = Uploads::new(root.path().into());
        uploads.append("me", ID, 0, b"ab").await.unwrap();
        assert!(uploads.append("me", ID, 5, b"cd").await.is_err(), "a part is missing");
        assert!(uploads.append("me", "../../etc/passwd", 0, b"x").await.is_err());
        uploads.discard("me", &ID.replace('0', "f")).await.unwrap();
        uploads.append("me", ID, 2, b"c").await.expect("another upload was given up, not this one");
        let sha512 = uploads.keep(uploads.part("me", ID).unwrap()).await.unwrap();
        assert_eq!(sha512, hex::encode(Sha512::digest(b"abc")));
        assert!(uploads.path("..").is_none());

        let path = uploads.path(&sha512).unwrap();
        let old = SystemTime::now() - GRACE * 2;
        std::fs::File::options().write(true).open(&path).unwrap().set_modified(old).unwrap();
        uploads.tidy([sha512.clone()].into()).await;
        assert!(uploads.path(&sha512).is_some());
        uploads.tidy(HashSet::new()).await;
        assert!(uploads.path(&sha512).is_none());
    }
}
