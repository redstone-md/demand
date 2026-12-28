//! Files the browser sends in parts, since one request holds only a few megabytes: put together in a hidden
//! folder on the machine, then moved into place in one step.

use std::collections::HashMap;
use std::time::Duration;

use demand_protocol::v1::{
    AppendFile, DeleteFile, Feature, ListFiles, MeasurePaths, MovePaths, PathMove, file_reply, file_request,
};
use voltrs::{Error, Result, log};

use super::files::{clean_path, unexpected};
use super::{NO_MACHINE, ServerService};
use crate::machines::application::{MachineService, OFFLINE};
use crate::servers::domain::Server;

/// One part stays under volt's 8 MiB body limit, with room for the form around it.
pub const MAX_PART: usize = 8 * 1024 * 1024 - 64 * 1024;
/// The largest file the file manager and the plugins tab take.
pub const MAX_UPLOAD: u64 = 100 << 20;
const FOLDER: &str = ".demand/uploads";
/// Uploads nobody finished are deleted when the next one starts.
const STALE: Duration = Duration::from_secs(24 * 60 * 60);
const WAIT: Duration = Duration::from_secs(120);
const OUTDATED: &str = "The agent on this machine is too old for large files; update the agent.";
const LOST: &str = "The upload lost its place; start it again.";
const TOO_LARGE: &str = "The file is too large.";
/// How the agent's answer about a missing file ends.
const MISSING: &str = "does not exist";
/// How it ends about a file that was taken for a folder.
const NO_FOLDER: &str = "is not a folder";

type Op = file_request::Op;
type Answer = file_reply::Result;

/// Where the parts of the upload `id` are put together; ids are 32 hexadecimal digits the browser makes up.
pub fn upload_path(id: &str) -> Result<String> {
    if id.len() != 32 || !id.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')) {
        return Err(Error::bad_request(LOST));
    }
    Ok(format!("{FOLDER}/{id}.zip"))
}

impl ServerService {
    /// Adds one part of an upload to its file on the machine.
    pub async fn append_upload(
        &self,
        server: &Server,
        machines: &MachineService,
        id: &str,
        offset: u64,
        content: Vec<u8>,
    ) -> Result<()> {
        let path = upload_path(id)?;
        if content.len() > MAX_PART {
            return Err(Error::bad_request(TOO_LARGE));
        }
        let site = Site::with(server, machines)?;
        if offset == 0 {
            site.tidy().await?;
        }
        site.done(Op::Append(AppendFile { path, offset, content })).await
    }

    /// Drops an upload that was given up.
    pub async fn discard_upload(&self, server: &Server, machines: &MachineService, id: &str) -> Result<()> {
        Site::of(server, machines)?.delete(upload_path(id)?).await
    }

    /// Moves a finished upload to `path`, in place of a file that is there. The old file stays until the new one
    /// has taken its place, so a game never sees half of it.
    pub async fn place_upload(&self, server: &Server, machines: &MachineService, id: &str, path: &str) -> Result<()> {
        let (upload, path) = (upload_path(id)?, clean_path(path)?);
        if path.is_empty() {
            return Err(Error::bad_request("Choose a file."));
        }
        let site = Site::with(server, machines)?;
        let sizes = site.sizes(vec![upload.clone(), path.clone()]).await?;
        let size = *sizes.get(&upload).ok_or_else(|| Error::bad_request(LOST))?;
        if size > MAX_UPLOAD {
            site.delete(upload).await?;
            return Err(Error::bad_request(TOO_LARGE));
        }
        let replaces = sizes.contains_key(&path);
        // The move below would take a folder of that name away with everything in it.
        if replaces && site.is_folder(&path).await? {
            return Err(Error::bad_request(format!("{path} is a folder")));
        }
        let old = format!("{FOLDER}/{id}.old");
        let mut moves = vec![PathMove { from: upload, to: path.clone() }];
        if replaces {
            moves.insert(0, PathMove { from: path, to: old.clone() });
        }
        site.done(Op::Move(MovePaths { moves, skip_missing: false })).await?;
        if replaces && let Err(error) = site.delete(old).await {
            // The new file is in place; the next upload tidies this one away.
            log::warn(&format!("server {}: a replaced file was not deleted: {}", server.id, error.message()));
        }
        Ok(())
    }
}

/// One server's files on its machine.
struct Site<'a> {
    machines: &'a MachineService,
    machine_id: &'a str,
    server_id: &'a str,
}

impl<'a> Site<'a> {
    fn of(server: &'a Server, machines: &'a MachineService) -> Result<Self> {
        let machine_id = server.machine_id.as_deref().ok_or_else(|| Error::bad_request(NO_MACHINE))?;
        Ok(Self { machines, machine_id, server_id: &server.id })
    }

    /// Refused while the machine is offline or its agent cannot move files.
    fn with(server: &'a Server, machines: &'a MachineService) -> Result<Self> {
        let site = Self::of(server, machines)?;
        let features = machines.live().features(site.machine_id).ok_or_else(|| Error::bad_request(OFFLINE))?;
        if !features.contains(&(Feature::FileTrees as i32)) {
            return Err(Error::bad_request(OUTDATED));
        }
        Ok(site)
    }

    async fn ask(&self, op: Op) -> Result<Answer> {
        self.machines.file_within(self.machine_id, self.server_id, op, WAIT).await
    }

    async fn done(&self, op: Op) -> Result<()> {
        match self.ask(op).await? {
            Answer::Done(_) => Ok(()),
            _ => Err(unexpected()),
        }
    }

    async fn delete(&self, path: String) -> Result<()> {
        match self.done(Op::Delete(DeleteFile { path })).await {
            Err(error) if missing(&error) => Ok(()),
            other => other,
        }
    }

    /// Bytes by path; paths that do not exist are left out.
    async fn sizes(&self, paths: Vec<String>) -> Result<HashMap<String, u64>> {
        match self.ask(Op::Measure(MeasurePaths { paths })).await? {
            Answer::Sizes(sizes) => Ok(sizes.paths.into_iter().map(|found| (found.path, found.bytes)).collect()),
            _ => Err(unexpected()),
        }
    }

    async fn is_folder(&self, path: &str) -> Result<bool> {
        match self.ask(Op::List(ListFiles { path: path.into() })).await {
            Ok(Answer::List(_)) => Ok(true),
            Ok(_) => Err(unexpected()),
            // Missing is what a link to nowhere looks like.
            Err(error) if missing(&error) || error.message().ends_with(NO_FOLDER) => Ok(false),
            Err(error) => Err(error),
        }
    }

    async fn tidy(&self) -> Result<()> {
        let entries = match self.ask(Op::List(ListFiles { path: FOLDER.into() })).await {
            Ok(Answer::List(list)) => list.entries,
            Ok(_) => return Err(unexpected()),
            Err(error) if missing(&error) => return Ok(()),
            Err(error) => return Err(error),
        };
        let now = u64::try_from(crate::app::now()).unwrap_or_default();
        for old in entries.into_iter().filter(|entry| entry.modified + STALE.as_secs() < now) {
            self.delete(format!("{FOLDER}/{}", old.name)).await?;
        }
        Ok(())
    }
}

fn missing(error: &Error) -> bool {
    error.message().ends_with(MISSING)
}
