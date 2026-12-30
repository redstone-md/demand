//! Writing one file of a server: beside the old one first, so a failure leaves that as it was.

use std::io;
use std::path::Path;
use std::sync::{Mutex, PoisonError};

use cap_std::fs::{Dir, Metadata};
use demand_protocol::v1::{WriteFile, file_reply};
use sha2::{Digest, Sha256};

use super::browse::{MAX_READ, MAX_WRITE, Outcome, entry, explain, give_to_game, open, refuse_link};

/// Held only while a finished file takes its place. The game's own writes do not wait for it: one that lands between
/// the check and the rename is lost, as with any editor.
static TURN: Mutex<()> = Mutex::new(());

pub fn file(dir: &Dir, request: &WriteFile) -> Outcome {
    let (path, content) = (request.path.as_str(), request.content.as_slice());
    let relative = entry(path)?;
    if content.len() > MAX_WRITE {
        return Err(format!("{path} is too large"));
    }
    refuse_link(dir, &relative, path)?;
    let old = dir.symlink_metadata(&relative).ok();
    if old.as_ref().is_some_and(Metadata::is_dir) {
        return Err(format!("{path} is a folder"));
    }
    let temp = relative.with_file_name(format!(".demand-{:016x}.part", rand::random::<u64>()));
    let written = fill(dir, &temp, content, old.as_ref()).map_err(|error| explain(path, error)).and_then(|()| {
        // Two writes that expect the same file: the second must see what the first left.
        let _turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
        if !request.expected_sha256.is_empty() && !holds(dir, &relative, &request.expected_sha256) {
            return Err(format!("{path} changed meanwhile. Load it again."));
        }
        dir.rename(&temp, dir, &relative).map_err(|error| explain(path, error))
    });
    if written.is_err() {
        let _ = dir.remove_file(&temp);
    }
    written.map(|()| file_reply::Result::Done(true))
}

/// A new file with `content`, the game's own, with the permissions of the one it takes the place of.
fn fill(dir: &Dir, temp: &Path, content: &[u8], old: Option<&Metadata>) -> io::Result<()> {
    let mut file = dir.create(temp)?;
    // Before the content: it may be a secret that only the game may read.
    if let Some(old) = old {
        file.set_permissions(old.permissions())?;
    }
    io::Write::write_all(&mut file, content)?;
    give_to_game(dir, &file.into_std())
}

fn holds(dir: &Dir, path: &Path, sha256: &str) -> bool {
    // Only a file that could be read whole has a hash to expect, and it may have grown or become a pipe since.
    let read = || -> io::Result<Option<Vec<u8>>> {
        let file = open(dir, path)?;
        if !file.metadata()?.is_file() {
            return Ok(None);
        }
        let mut data = Vec::new();
        io::Read::read_to_end(&mut io::Read::take(file, MAX_READ + 1), &mut data)?;
        Ok(Some(data).filter(|data| data.len() as u64 <= MAX_READ))
    };
    matches!(read(), Ok(Some(data)) if hex::encode(Sha256::digest(&data)).eq_ignore_ascii_case(sha256))
}

#[cfg(test)]
mod tests {
    use super::super::browse::run;
    use super::*;
    use demand_protocol::v1::file_request;

    #[test]
    fn a_write_replaces_the_whole_file_or_nothing() {
        use std::os::unix::fs::PermissionsExt;
        let root = std::env::temp_dir().join(format!("demand-write-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("start.sh"), "old").unwrap();
        std::fs::set_permissions(root.join("start.sh"), std::fs::Permissions::from_mode(0o750)).unwrap();
        let write = |expected: &str| {
            let path = "start.sh".into();
            let write = WriteFile { path, content: b"new".to_vec(), expected_sha256: expected.into() };
            run(&root, file_request::Op::Write(write))
        };

        assert!(matches!(write(&"0".repeat(64)), file_reply::Result::Error(_)));
        assert_eq!(std::fs::read_to_string(root.join("start.sh")).unwrap(), "old");
        assert_eq!(write(&hex::encode(Sha256::digest("old"))), file_reply::Result::Done(true));
        assert_eq!(std::fs::read_to_string(root.join("start.sh")).unwrap(), "new");
        assert_eq!(std::fs::metadata(root.join("start.sh")).unwrap().permissions().mode() & 0o777, 0o750);
        assert_eq!(std::fs::read_dir(&root).unwrap().count(), 1, "a temporary file stayed");

        // A pipe nobody writes to must not hold up the writes of other servers.
        std::fs::remove_file(root.join("start.sh")).unwrap();
        assert!(std::process::Command::new("mkfifo").arg(root.join("start.sh")).status().unwrap().success());
        assert!(matches!(write(&hex::encode(Sha256::digest(""))), file_reply::Result::Error(_)));
        std::fs::remove_dir_all(&root).unwrap();
    }
}
