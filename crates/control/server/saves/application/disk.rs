//! A server's data directory as the saves need it: whole folders moved, copied, unpacked and measured by the
//! machine's agent.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use demand_protocol::v1::{
    AppendFile, CopyPath, DeleteFile, Feature, FileEntry, FileKind, ListFiles, MakeFolder, MeasurePaths, MovePaths,
    PathMove, PathSize, ReadFile, RemoteFile, UnpackArchive, file_reply, file_request, unpack_archive,
};
use voltrs::{Error, Result};

use crate::machines::application::MachineService;
use crate::saves::domain::archive::Item;
use crate::saves::domain::layout::Move;
use crate::servers::domain::Server;

pub const NO_MACHINE: &str = "Choose a machine for this server in its settings first.";
pub const OFFLINE: &str = "The server's machine is offline; its saves are on it.";
pub const OUTDATED: &str = "The agent on this machine is too old for saves; update the agent.";
/// The agent's answer about a server that never started.
const NO_FILES: &str = "This server has no files yet: start it once.";
/// How the agent's answer about a missing file ends.
const MISSING: &str = "does not exist";
/// Moves are renames, but a large folder is walked when it is measured or deleted.
const WALK: Duration = Duration::from_secs(120);
/// Copies and archives of worlds of many gigabytes on a slow disk.
const LONG: Duration = Duration::from_secs(60 * 60);
/// How far an unpacked archive is searched for a save.
const DEPTH: usize = 5;
const FOLDERS: usize = 300;

type Op = file_request::Op;
type Answer = file_reply::Result;

/// One server's files on its machine.
#[derive(Clone)]
pub struct Disk {
    pub machines: Arc<MachineService>,
    pub machine_id: String,
    pub server_id: String,
}

impl Disk {
    /// Refused while the machine is offline or its agent cannot move folders.
    pub fn of(server: &Server, machines: &Arc<MachineService>) -> Result<Self> {
        let machine_id = server.machine_id.clone().ok_or_else(|| Error::bad_request(NO_MACHINE))?;
        let features = machines.live().features(&machine_id).ok_or_else(|| Error::bad_request(OFFLINE))?;
        if !features.contains(&(Feature::FileTrees as i32)) {
            return Err(Error::bad_request(OUTDATED));
        }
        Ok(Self { machines: machines.clone(), machine_id, server_id: server.id.clone() })
    }

    async fn ask(&self, op: Op, limit: Duration) -> Result<Answer> {
        self.machines.file_within(&self.machine_id, &self.server_id, op, limit).await
    }

    async fn done(&self, op: Op, limit: Duration) -> Result<()> {
        match self.ask(op, limit).await? {
            Answer::Done(_) => Ok(()),
            _ => Err(unexpected()),
        }
    }

    /// The entries of a folder; none when it does not exist.
    pub async fn list(&self, path: &str) -> Result<Vec<FileEntry>> {
        match self.ask(Op::List(ListFiles { path: path.into() }), WALK).await {
            Ok(Answer::List(list)) => Ok(list.entries),
            Ok(_) => Err(unexpected()),
            Err(error) if missing(&error) => Ok(Vec::new()),
            Err(error) => Err(error),
        }
    }

    /// A small file; `None` when it does not exist.
    pub async fn read(&self, path: &str) -> Result<Option<Vec<u8>>> {
        match self.ask(Op::Read(ReadFile { path: path.into(), ..ReadFile::default() }), WALK).await {
            Ok(Answer::Content(content)) => Ok(Some(content.data)),
            Ok(_) => Err(unexpected()),
            Err(error) if missing(&error) => Ok(None),
            Err(error) => Err(error),
        }
    }

    /// Creates or replaces a small file and the folders above it.
    pub async fn write(&self, path: &str, content: Vec<u8>) -> Result<()> {
        self.append(path, 0, content).await
    }

    /// Adds the next part of a file that is `offset` bytes long; 0 starts it anew.
    pub async fn append(&self, path: &str, offset: u64, content: Vec<u8>) -> Result<()> {
        self.done(Op::Append(AppendFile { path: path.into(), offset, content }), WALK).await
    }

    /// All moves or none; what is not there is left out.
    pub async fn exchange(&self, moves: Vec<Move>) -> Result<()> {
        let moves = moves.into_iter().map(|(from, to)| PathMove { from, to }).collect();
        self.done(Op::Move(MovePaths { moves, skip_missing: true }), WALK).await
    }

    pub async fn copy(&self, from: &str, to: &str) -> Result<()> {
        self.done(Op::Copy(CopyPath { from: from.into(), to: to.into() }), LONG).await
    }

    /// Deletes a file or folder, if it is there.
    pub async fn delete(&self, path: &str) -> Result<()> {
        match self.done(Op::Delete(DeleteFile { path: path.into() }), LONG).await {
            Err(error) if missing(&error) => Ok(()),
            other => other,
        }
    }

    /// Makes `path` and the folders above it that are missing.
    pub async fn make_folder(&self, path: &str) -> Result<()> {
        for end in path.match_indices('/').map(|(index, _)| index).chain([path.len()]) {
            let made = self.done(Op::MakeFolder(MakeFolder { path: path[..end].into() }), WALK).await;
            match made {
                Err(error) if !error.message().ends_with("already exists") => return Err(error),
                _ => {}
            }
        }
        Ok(())
    }

    /// Unpacks an uploaded archive, which is deleted, or one from a catalogue's file server.
    pub async fn unpack(&self, source: ArchiveSource, to: &str) -> Result<()> {
        let source = match source {
            ArchiveSource::Upload(path) => unpack_archive::Source::Path(path),
            ArchiveSource::Remote(remote) => unpack_archive::Source::Remote(remote),
        };
        let request = UnpackArchive { source: Some(source), to: to.into(), ..UnpackArchive::default() };
        self.done(Op::Unpack(request), LONG).await
    }

    /// Size and age by path; paths that do not exist are left out.
    pub async fn measure(&self, paths: Vec<String>) -> Result<HashMap<String, PathSize>> {
        match self.ask(Op::Measure(MeasurePaths { paths }), WALK).await? {
            Answer::Sizes(sizes) => Ok(sizes.paths.into_iter().map(|size| (size.path.clone(), size)).collect()),
            _ => Err(unexpected()),
        }
    }

    /// What is in `folder`, down to where archives keep a save.
    pub async fn tree(&self, folder: &str) -> Result<Vec<Item>> {
        let mut items = Vec::new();
        let mut open = vec![String::new()];
        let mut listed = 0;
        while let Some(path) = open.pop() {
            listed += 1;
            if listed > FOLDERS {
                break;
            }
            let full = if path.is_empty() { folder.to_owned() } else { format!("{folder}/{path}") };
            for entry in self.list(&full).await? {
                let inner = if path.is_empty() { entry.name.clone() } else { format!("{path}/{}", entry.name) };
                let is_folder = entry.kind() == FileKind::Folder;
                if is_folder && inner.matches('/').count() < DEPTH {
                    // The nearest folders come first, so a large archive is searched from its root.
                    open.insert(0, inner.clone());
                }
                items.push(Item { path: inner, folder: is_folder });
            }
        }
        Ok(items)
    }
}

/// Where an archive to unpack is.
pub enum ArchiveSource {
    /// A path in the data directory.
    Upload(String),
    Remote(RemoteFile),
}

/// Whether the server has no data folder, since it never started.
pub fn unstarted(error: &Error) -> bool {
    error.message() == NO_FILES
}

fn missing(error: &Error) -> bool {
    error.message().ends_with(MISSING)
}

fn unexpected() -> Error {
    Error::bad_request("The agent answered something else; update it.")
}
