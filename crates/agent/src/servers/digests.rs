//! Digests of files in a server's data directory, so the control plane can identify plugin and mod jars
//! without reading them.

use std::io::{self, Read};

use cap_std::fs::Dir;
use demand_protocol::v1::{FileHash, FileHashes, file_reply};
use sha1::{Digest, Sha1};

use super::browse::{Outcome, explain, modified, relative};

/// Bounds one request, so a folder full of names cannot keep the agent busy for long.
const MAX_NAMES: usize = 500;

/// The SHA-1 of each named regular file in `folder`. Links and missing names are skipped, not followed.
pub fn hash(dir: &Dir, folder: &str, names: &[String]) -> Outcome {
    let path = relative(folder)?;
    if names.len() > MAX_NAMES {
        return Err(format!("At most {MAX_NAMES} files can be checked at once."));
    }
    let folder_dir = if path.as_os_str().is_empty() {
        dir.try_clone().map_err(|error| explain(folder, error))?
    } else {
        dir.open_dir(&path).map_err(|error| explain(folder, error))?
    };
    let mut files = Vec::with_capacity(names.len());
    for name in names {
        if name.is_empty() || name.contains(['/', '\0']) || matches!(name.as_str(), "." | "..") {
            continue;
        }
        let Ok(meta) = folder_dir.symlink_metadata(name) else { continue };
        if !meta.is_file() {
            continue;
        }
        let Ok(file) = folder_dir.open(name) else { continue };
        let sha1 = digest(file.into_std()).map_err(|error| explain(name, error))?;
        files.push(FileHash { name: name.clone(), sha1, size: meta.len(), modified: modified(&meta) });
    }
    Ok(file_reply::Result::Hashes(FileHashes { files }))
}

pub(super) fn digest(mut file: impl Read) -> io::Result<String> {
    let mut hasher = Sha1::new();
    let mut buffer = vec![0; 64 * 1024];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            return Ok(hex::encode(hasher.finalize()));
        }
        hasher.update(&buffer[..read]);
    }
}
