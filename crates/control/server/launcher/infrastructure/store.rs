//! Files on this instance's disk: the lists of what each server's players need, and the files no site hands out,
//! named by their SHA-256.

use std::collections::{HashMap, HashSet};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, SystemTime};

use bytes::Bytes;
use sha2::{Digest, Sha256};
use tokio::fs;
use voltrs::{Result, log};

use crate::app::ResultExt;
use crate::launcher::application::Digested;
use crate::launcher::domain::{Content, Source};

/// A file no list names stays this long: a build that is under way may be about to use it.
const GRACE: Duration = Duration::from_secs(3600);

pub struct Store {
    root: PathBuf,
    /// Lists by server: a launcher asks for each file of one on its own.
    read: Mutex<HashMap<String, Arc<Content>>>,
}

impl Store {
    pub fn new(root: PathBuf) -> Self {
        Self { root, read: Mutex::default() }
    }

    fn lists(&self) -> PathBuf {
        self.root.join("servers")
    }

    fn blobs(&self) -> PathBuf {
        self.root.join("files")
    }

    /// Server ids are UUIDs; anything else is no file here.
    fn list(&self, server_id: &str) -> Option<PathBuf> {
        let plain = !server_id.is_empty() && server_id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
        plain.then(|| self.lists().join(format!("{server_id}.json")))
    }

    /// The list of a server; one that cannot be read counts as none and is made again.
    pub async fn content(&self, server_id: &str) -> Option<Arc<Content>> {
        if let Some(content) = self.cache().get(server_id) {
            return Some(content.clone());
        }
        let text = fs::read(self.list(server_id)?).await.ok()?;
        let content = Arc::new(serde_json::from_slice(&text).ok()?);
        self.cache().insert(server_id.to_owned(), Arc::clone(&content));
        Some(content)
    }

    pub async fn save(&self, server_id: &str, content: Content) -> Result<()> {
        let Some(path) = self.list(server_id) else { return Ok(()) };
        let text = serde_json::to_vec(&content).or_internal("cannot write the list of files")?;
        fs::create_dir_all(self.lists()).await.or_internal("cannot create the launcher's folder")?;
        write(&path, &text).or_internal("cannot keep the list of files")?;
        self.cache().insert(server_id.to_owned(), Arc::new(content));
        Ok(())
    }

    pub async fn forget(&self, server_id: &str) {
        self.cache().remove(server_id);
        if let Some(path) = self.list(server_id) {
            let _ = fs::remove_file(path).await;
        }
    }

    fn cache(&self) -> MutexGuard<'_, HashMap<String, Arc<Content>>> {
        self.read.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Where a file to be kept is written first, on the same disk.
    pub async fn scratch(&self) -> Result<tempfile::TempDir> {
        let folder = self.root.join("tmp");
        fs::create_dir_all(&folder).await.or_internal("cannot create the launcher's folder")?;
        tempfile::tempdir_in(folder).or_internal("cannot create a temporary folder")
    }

    /// Keeps `content` for launchers to load. Blocks on the disk.
    pub fn keep(&self, content: &[u8]) -> io::Result<Digested> {
        let sha256 = hex::encode(Sha256::digest(content));
        let path = self.blobs().join(&sha256);
        // Written again when it is there, which makes it young enough to outlive the next tidying.
        std::fs::create_dir_all(self.blobs())?;
        write(&path, content)?;
        Ok(Digested { sha256, size: content.len() as u64 })
    }

    pub async fn read(&self, sha256: &str) -> Option<Bytes> {
        let plain = sha256.len() == 64 && sha256.bytes().all(|b| b.is_ascii_hexdigit());
        fs::read(self.blobs().join(sha256)).await.ok().filter(|_| plain).map(Bytes::from)
    }

    /// Deletes kept files that no list names any more.
    pub async fn tidy(&self) {
        let used = match self.used().await {
            Ok(used) => used,
            // A list that cannot be read may name any file.
            Err(error) => return log::warn(&format!("the launcher's files were not tidied: {error}")),
        };
        let Ok(mut files) = fs::read_dir(self.blobs()).await else { return };
        while let Ok(Some(file)) = files.next_entry().await {
            let fresh = match file.metadata().await.and_then(|meta| meta.modified()) {
                Ok(modified) => SystemTime::now().duration_since(modified).unwrap_or_default() < GRACE,
                Err(_) => true,
            };
            if !fresh && !used.contains(file.file_name().to_string_lossy().as_ref()) {
                let _ = fs::remove_file(file.path()).await;
            }
        }
    }

    async fn used(&self) -> io::Result<HashSet<String>> {
        let mut used = HashSet::new();
        let mut lists = match fs::read_dir(self.lists()).await {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(used),
            lists => lists?,
        };
        while let Some(list) = lists.next_entry().await? {
            let content: Content = serde_json::from_slice(&fs::read(list.path()).await?)?;
            used.extend(content.icons().map(|(_, icon)| icon.to_owned()));
            used.extend(content.files.into_iter().filter(|file| file.source == Source::Kept).map(|file| file.sha256));
        }
        Ok(used)
    }
}

/// Writes beside the file and moves it into place, so a reader never sees half of it.
fn write(path: &Path, content: &[u8]) -> io::Result<()> {
    let partial = path.with_file_name(format!(".{}.part", uuid::Uuid::new_v4().simple()));
    std::fs::write(&partial, content)?;
    std::fs::rename(&partial, path)
}
