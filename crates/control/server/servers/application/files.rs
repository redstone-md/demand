//! The file manager: a server's data directory on its machine, read and changed through its agent.
//!
//! Paths are checked here and again by the agent, which is the one that keeps them inside the data
//! directory; this side only refuses what can never be valid, with a message the form can show.

use demand_protocol::v1::{
    DeleteFile, FileEntry, FileKind, ListFiles, MakeFolder, ReadFile, RenameFile, WriteFile, file_reply, file_request,
};
use voltrs::{Error, Result};

use super::{NO_MACHINE, ServerService};
use crate::machines::application::MachineService;
use crate::servers::domain::Server;

/// The editor opens files up to this size; the agent refuses larger ones too.
pub const MAX_TEXT: usize = 1 << 20;
/// Uploads stay under volt's 8 MiB body limit, with room for the form around the file.
pub const MAX_UPLOAD: usize = 8 * 1024 * 1024 - 64 * 1024;
const MAX_PATH: usize = 4096;
const MAX_NAME: usize = 255;

/// A folder's entries, folders first, each group by name.
pub struct Folder {
    pub path: String,
    pub entries: Vec<FileEntry>,
    /// The agent sent only part of a very large folder.
    pub truncated: bool,
}

/// A path below the data directory, as parts joined with `/`; empty for the directory itself.
pub fn clean_path(path: &str) -> Result<String> {
    let parts: Vec<&str> = path.split('/').filter(|part| !part.is_empty()).collect();
    if path.len() > MAX_PATH || path.contains('\0') || parts.iter().any(|part| matches!(*part, "." | "..")) {
        return Err(Error::bad_request("This path leads outside the server's files."));
    }
    Ok(parts.join("/"))
}

/// One name inside a folder: no separators, not `.` or `..`.
pub fn clean_name(field: &'static str, name: &str) -> Result<String> {
    let name = name.trim();
    let invalid = name.is_empty() || name.len() > MAX_NAME || name.contains(['/', '\0']) || matches!(name, "." | "..");
    if invalid {
        return Err(Error::validation([(field, "Use a name of up to 255 characters without slashes")]));
    }
    Ok(name.to_owned())
}

/// `folder` and `name` joined; both already clean.
pub fn join(folder: &str, name: &str) -> String {
    if folder.is_empty() { name.to_owned() } else { format!("{folder}/{name}") }
}

impl ServerService {
    pub async fn list_files(&self, server: &Server, machines: &MachineService, path: &str) -> Result<Folder> {
        let path = clean_path(path)?;
        let op = file_request::Op::List(ListFiles { path: path.clone() });
        let file_reply::Result::List(list) = self.on_machine(server, machines, op).await? else {
            return Err(unexpected());
        };
        let mut entries = list.entries;
        entries.sort_by(|a, b| {
            let folder = |entry: &FileEntry| entry.kind() != FileKind::Folder;
            folder(a).cmp(&folder(b)).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        });
        Ok(Folder { path, entries, truncated: list.truncated })
    }

    /// The file as text; files that are not UTF-8 cannot be edited here.
    pub async fn read_file(&self, server: &Server, machines: &MachineService, path: &str) -> Result<String> {
        String::from_utf8(self.read_bytes(server, machines, path).await?)
            .map_err(|_| Error::bad_request("This file is not text, so it cannot be opened here."))
    }

    /// The file's bytes, up to the agent's 1 MiB read limit.
    pub(super) async fn read_bytes(&self, server: &Server, machines: &MachineService, path: &str) -> Result<Vec<u8>> {
        let path = clean_path(path)?;
        let op = file_request::Op::Read(ReadFile { path, ..ReadFile::default() });
        let file_reply::Result::Content(content) = self.on_machine(server, machines, op).await? else {
            return Err(unexpected());
        };
        Ok(content.data)
    }

    /// Creates or replaces a file with `content`, at most `limit` bytes.
    pub async fn write_file(
        &self,
        server: &Server,
        machines: &MachineService,
        path: &str,
        content: Vec<u8>,
        limit: usize,
    ) -> Result<()> {
        let path = clean_path(path)?;
        if path.is_empty() {
            return Err(Error::bad_request("Choose a file."));
        }
        if content.len() > limit {
            return Err(Error::bad_request("The file is too large."));
        }
        self.done(server, machines, file_request::Op::Write(WriteFile { path, content })).await
    }

    pub async fn make_folder(
        &self,
        server: &Server,
        machines: &MachineService,
        folder: &str,
        name: &str,
    ) -> Result<()> {
        let path = join(&clean_path(folder)?, &clean_name("name", name)?);
        self.done(server, machines, file_request::Op::MakeFolder(MakeFolder { path })).await
    }

    /// Renames `name` in `folder` to `to`, in the same folder.
    pub async fn rename_file(
        &self,
        server: &Server,
        machines: &MachineService,
        folder: &str,
        name: &str,
        to: &str,
    ) -> Result<()> {
        let folder = clean_path(folder)?;
        let from = join(&folder, &clean_name("name", name)?);
        let to = join(&folder, &clean_name("to", to)?);
        self.done(server, machines, file_request::Op::Rename(RenameFile { from, to })).await
    }

    /// Deletes a file, or a folder with everything in it.
    pub async fn delete_file(&self, server: &Server, machines: &MachineService, path: &str) -> Result<()> {
        let path = clean_path(path)?;
        if path.is_empty() {
            return Err(Error::bad_request("The server's own folder cannot be deleted."));
        }
        self.done(server, machines, file_request::Op::Delete(DeleteFile { path })).await
    }

    async fn done(&self, server: &Server, machines: &MachineService, op: file_request::Op) -> Result<()> {
        match self.on_machine(server, machines, op).await? {
            file_reply::Result::Done(_) => Ok(()),
            _ => Err(unexpected()),
        }
    }

    async fn on_machine(
        &self,
        server: &Server,
        machines: &MachineService,
        op: file_request::Op,
    ) -> Result<file_reply::Result> {
        let machine_id = server.machine_id.as_deref().ok_or_else(|| Error::bad_request(NO_MACHINE))?;
        machines.file(machine_id, &server.id, op).await
    }
}

fn unexpected() -> Error {
    Error::bad_request("The agent answered something else; update it.")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_and_names_stay_below_the_data_directory() {
        assert_eq!(clean_path("/world//region/").unwrap(), "world/region");
        assert_eq!(clean_path("").unwrap(), "");
        for path in ["..", "a/../..", "./a", "a\0b"] {
            assert!(clean_path(path).is_err(), "{path:?} was accepted");
        }
        for name in ["", "..", "a/b", " . "] {
            assert!(clean_name("name", name).is_err(), "{name:?} was accepted");
        }
        assert_eq!(join("", "a"), "a");
        assert_eq!(join("w", "a"), "w/a");
    }
}
