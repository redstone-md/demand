//! The file manager's operations on one server's data directory.
//!
//! Every path is resolved through a capability handle on the data directory (cap-std, on Linux
//! `openat2` with `RESOLVE_BENEATH`), so neither `..` nor a link the game planted can reach outside
//! it, even when the link appears between a check and its use. The agent runs as root: a followed
//! link would let a server read or overwrite any file on the machine.

use std::io::{self, Read};
use std::path::{Component, Path, PathBuf};
use std::time::UNIX_EPOCH;

use cap_std::ambient_authority;
use cap_std::fs::{Dir, Metadata};
use demand_protocol::v1::{
    FileContent, FileEntry, FileKind, FileList, FileReply, FileRequest, agent_message, file_reply, file_request,
};

use super::{Supervisor, digests, fetch};

/// Larger files cannot be opened in the browser's editor.
pub const MAX_READ: u64 = 1 << 20;
/// The control plane sends at most 8 MiB; this only bounds a misbehaving one.
const MAX_WRITE: usize = 16 << 20;
const MAX_PATH: usize = 4096;
/// Keeps a listing far below the gateway's 4 MiB message limit.
const MAX_ENTRIES: usize = 5000;

pub(super) type Outcome = Result<file_reply::Result, String>;

impl Supervisor {
    /// Runs one file manager operation in the server's data directory and sends the answer back.
    pub fn file(&self, request: FileRequest) {
        let supervisor = self.clone();
        let (id, data) = (request.request_id, self.data(&request.server_id));
        match (data, request.op) {
            // Downloads wait on the network, so they run on the runtime rather than a blocking thread.
            (Ok(data), Some(file_request::Op::Download(download))) => {
                tokio::spawn(async move { supervisor.answer(id, fetch::download(data, download).await) });
            }
            (Ok(data), Some(op)) => {
                tokio::task::spawn_blocking(move || supervisor.answer(id, run(&data, op)));
            }
            (Err(error), _) => self.answer(id, file_reply::Result::Error(format!("{error:#}"))),
            (_, None) => self.answer(id, file_reply::Result::Error("unknown file operation".into())),
        }
    }

    fn answer(&self, request_id: u64, result: file_reply::Result) {
        let reply = FileReply { request_id, result: Some(result) };
        let _ = self.inner.updates.send(agent_message::Body::FileReply(reply));
    }
}

/// Runs one operation inside `root`; failures come back as a message for the user.
pub fn run(root: &Path, op: file_request::Op) -> file_reply::Result {
    apply(root, op).unwrap_or_else(file_reply::Result::Error)
}

fn apply(root: &Path, op: file_request::Op) -> Outcome {
    use file_request::Op;
    let dir = match Dir::open_ambient_dir(root, ambient_authority()) {
        Ok(dir) => dir,
        // A server that never started has no directory yet; its root is simply empty.
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return match op {
                Op::List(list) if list.path.is_empty() => Ok(file_reply::Result::List(FileList::default())),
                _ => Err("This server has no files yet: start it once.".into()),
            };
        }
        Err(error) => return Err(format!("Cannot open the server's files: {error}")),
    };
    match op {
        Op::List(list) => self::list(&dir, &list.path),
        Op::Read(read) => self::read(&dir, &read.path),
        Op::Write(write) => self::write(&dir, &write.path, &write.content),
        Op::MakeFolder(folder) => make_folder(&dir, &folder.path),
        Op::Rename(rename) => self::rename(&dir, &rename.from, &rename.to),
        Op::Delete(delete) => self::delete(&dir, &delete.path),
        Op::Hash(hash) => digests::hash(&dir, &hash.folder, &hash.names),
        Op::Download(_) => Err("downloads are not run here".into()),
        Op::Move(_) | Op::Copy(_) | Op::Unpack(_) | Op::Measure(_) | Op::Append(_) => {
            Err("this agent cannot do that yet; update it".into())
        }
    }
}

/// A path below the data directory: relative, with plain parts only. The capability handle refuses
/// escapes anyway; this gives a clear message and keeps `.` and `..` out of every operation.
pub fn relative(path: &str) -> Result<PathBuf, String> {
    let refused = || format!("{path} is outside the server's files");
    if path.len() > MAX_PATH || path.contains('\0') || path.starts_with('/') {
        return Err(refused());
    }
    let parsed = Path::new(path);
    if parsed.components().any(|part| !matches!(part, Component::Normal(_))) {
        return Err(refused());
    }
    Ok(parsed.to_owned())
}

/// Like `relative`, but never the data directory itself.
pub(super) fn entry(path: &str) -> Result<PathBuf, String> {
    let relative = relative(path)?;
    if relative.as_os_str().is_empty() {
        return Err("Choose a file or folder.".into());
    }
    Ok(relative)
}

fn list(dir: &Dir, path: &str) -> Outcome {
    let relative = relative(path)?;
    let folder = if relative.as_os_str().is_empty() {
        dir.try_clone().map_err(|error| explain(path, error))?
    } else {
        dir.open_dir(&relative).map_err(|error| explain(path, error))?
    };
    let mut entries = Vec::new();
    let mut truncated = false;
    for item in folder.entries().map_err(|error| explain(path, error))? {
        let item = item.map_err(|error| explain(path, error))?;
        if entries.len() == MAX_ENTRIES {
            truncated = true;
            break;
        }
        let name = item.file_name();
        // Links are described, never followed, so their size and time are the link's own.
        let Ok(meta) = folder.symlink_metadata(&name) else { continue };
        entries.push(FileEntry {
            name: name.to_string_lossy().into_owned(),
            kind: kind(&meta).into(),
            size: if meta.is_file() { meta.len() } else { 0 },
            modified: modified(&meta),
        });
    }
    Ok(file_reply::Result::List(FileList { entries, truncated }))
}

fn read(dir: &Dir, path: &str) -> Outcome {
    let relative = entry(path)?;
    refuse_link(dir, &relative, path)?;
    let file = dir.open(&relative).map_err(|error| explain(path, error))?;
    let meta = file.metadata().map_err(|error| explain(path, error))?;
    if !meta.is_file() {
        return Err(format!("{path} is not a file"));
    }
    if meta.len() > MAX_READ {
        return Err(format!("{path} is larger than 1 MiB; download it another way"));
    }
    let mut data = Vec::with_capacity(usize::try_from(meta.len()).unwrap_or_default());
    // The game may be writing the file; reading stops at the limit whatever its size is now.
    file.take(MAX_READ + 1).read_to_end(&mut data).map_err(|error| explain(path, error))?;
    if data.len() as u64 > MAX_READ {
        return Err(format!("{path} is larger than 1 MiB; download it another way"));
    }
    Ok(file_reply::Result::Content(FileContent { data }))
}

fn write(dir: &Dir, path: &str, content: &[u8]) -> Outcome {
    let relative = entry(path)?;
    if content.len() > MAX_WRITE {
        return Err(format!("{path} is too large"));
    }
    refuse_link(dir, &relative, path)?;
    if dir.symlink_metadata(&relative).is_ok_and(|meta| meta.is_dir()) {
        return Err(format!("{path} is a folder"));
    }
    let mut file = dir.create(&relative).map_err(|error| explain(path, error))?;
    io::Write::write_all(&mut file, content).map_err(|error| explain(path, error))?;
    give_to_game(dir, &file.into_std()).map_err(|error| explain(path, error))?;
    Ok(file_reply::Result::Done(true))
}

fn make_folder(dir: &Dir, path: &str) -> Outcome {
    let relative = entry(path)?;
    dir.create_dir(&relative).map_err(|error| explain(path, error))?;
    // `open_dir` gives an `O_PATH` handle, which cannot change owners; a read-only open of the folder can.
    let folder = dir.open(&relative).map_err(|error| explain(path, error))?;
    give_to_game(dir, &folder.into_std()).map_err(|error| explain(path, error))?;
    Ok(file_reply::Result::Done(true))
}

fn rename(dir: &Dir, from: &str, to: &str) -> Outcome {
    let (source, target) = (entry(from)?, entry(to)?);
    dir.symlink_metadata(&source).map_err(|error| explain(from, error))?;
    if dir.symlink_metadata(&target).is_ok() {
        return Err(format!("{to} already exists"));
    }
    dir.rename(&source, dir, &target).map_err(|error| explain(to, error))?;
    Ok(file_reply::Result::Done(true))
}

fn delete(dir: &Dir, path: &str) -> Outcome {
    let relative = entry(path)?;
    let meta = dir.symlink_metadata(&relative).map_err(|error| explain(path, error))?;
    // A link is removed itself; what it points to stays.
    let removed = if meta.is_dir() { dir.remove_dir_all(&relative) } else { dir.remove_file(&relative) };
    removed.map_err(|error| explain(path, error))?;
    Ok(file_reply::Result::Done(true))
}

/// Links are listed but never followed, even to a file inside the server's directory.
pub(super) fn refuse_link(dir: &Dir, relative: &Path, path: &str) -> Result<(), String> {
    if dir.symlink_metadata(relative).is_ok_and(|meta| meta.is_symlink()) {
        return Err(format!("{path} is a link; open the file it points to"));
    }
    Ok(())
}

/// Files the agent creates as root would be read-only to the game, so a new entry takes the owner of the
/// server's data directory, which the agent hands to the game's user before the first start.
pub(super) fn give_to_game(dir: &Dir, file: &std::fs::File) -> io::Result<()> {
    use std::os::unix::fs::MetadataExt;
    let owner = dir.open(".")?.into_std().metadata()?;
    let created = file.metadata()?;
    if (created.uid(), created.gid()) == (owner.uid(), owner.gid()) {
        return Ok(());
    }
    std::os::unix::fs::fchown(file, Some(owner.uid()), Some(owner.gid()))
}

fn kind(meta: &Metadata) -> FileKind {
    let kind = meta.file_type();
    if kind.is_symlink() {
        FileKind::Link
    } else if kind.is_dir() {
        FileKind::Folder
    } else if kind.is_file() {
        FileKind::File
    } else {
        FileKind::Other
    }
}

pub(super) fn modified(meta: &Metadata) -> u64 {
    let modified = meta.modified().map(|time| time.into_std());
    modified.ok().and_then(|time| time.duration_since(UNIX_EPOCH).ok()).map_or(0, |since| since.as_secs())
}

pub(super) fn explain(path: &str, error: io::Error) -> String {
    match error.kind() {
        io::ErrorKind::NotFound => format!("{path} does not exist"),
        io::ErrorKind::AlreadyExists => format!("{path} already exists"),
        io::ErrorKind::PermissionDenied => format!("{path} is outside the server's files or not accessible"),
        io::ErrorKind::NotADirectory => format!("{path} is not a folder"),
        io::ErrorKind::IsADirectory => format!("{path} is a folder"),
        _ => format!("{path}: {error}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use demand_protocol::v1::{ListFiles, ReadFile, WriteFile};

    fn op(root: &Path, op: file_request::Op) -> file_reply::Result {
        run(root, op)
    }

    #[test]
    fn nothing_outside_the_data_directory_is_reachable() {
        let base = std::env::temp_dir().join(format!("demand-browse-{}", std::process::id()));
        let root = base.join("server");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(base.join("secret"), "host").unwrap();
        std::os::unix::fs::symlink(base.join("secret"), root.join("link")).unwrap();
        std::os::unix::fs::symlink(&base, root.join("up")).unwrap();
        std::fs::create_dir(root.join("world")).unwrap();
        std::fs::write(root.join("world/level"), "game").unwrap();
        std::os::unix::fs::symlink(root.join("world/level"), root.join("inner")).unwrap();

        for path in ["../secret", "/etc/passwd", "link", "up/secret", "a/../../secret", "inner"] {
            let read = op(&root, file_request::Op::Read(ReadFile { path: path.into() }));
            assert!(matches!(read, file_reply::Result::Error(_)), "{path} was readable");
        }
        let escape = file_request::Op::Write(WriteFile { path: "up/secret".into(), content: b"game".to_vec() });
        assert!(matches!(op(&root, escape), file_reply::Result::Error(_)));
        assert_eq!(std::fs::read_to_string(base.join("secret")).unwrap(), "host");
        let through = file_request::Op::Write(WriteFile { path: "inner".into(), content: Vec::new() });
        assert!(matches!(op(&root, through), file_reply::Result::Error(_)));
        assert_eq!(std::fs::read_to_string(root.join("world/level")).unwrap(), "game");

        let listed = op(&root, file_request::Op::List(ListFiles { path: String::new() }));
        let file_reply::Result::List(list) = listed else { panic!("root listing failed") };
        assert!(list.entries.iter().all(|entry| entry.kind() == FileKind::Link || entry.name == "world"));
        let folder = op(&root, file_request::Op::MakeFolder(demand_protocol::v1::MakeFolder { path: "new".into() }));
        assert_eq!(folder, file_reply::Result::Done(true));
        std::fs::remove_dir_all(&base).unwrap();
    }
}
