//! The settings of one Rust plugin: a JSON file the plugin writes when it is first loaded. The page changes single
//! values or the whole text; nothing is written over a file that changed since it was loaded.

use demand_protocol::v1::{FileKind, ListFiles, ReadFile, WriteFile, file_reply, file_request};
use sha2::{Digest, Sha256};
use voltrs::{Error, Result};

use super::installed::unexpected;
use super::manage::{done, plugin_file};
use super::{PluginService, Target};
use crate::machines::application::MachineService;
use crate::plugins::domain::{SettingChange, SettingField, fields, patched};
use crate::servers::application::{MAX_TEXT, join};

pub struct SettingsFile {
    pub path: String,
    /// `None` until the plugin has written the file.
    pub text: Option<String>,
    /// SHA-256 of the file; a save must name the one it changes.
    pub hash: String,
    /// `None` when the text is not JSON a form can show.
    pub fields: Option<Vec<SettingField>>,
}

pub enum SettingsEdit {
    Values(Vec<SettingChange>),
    Text(String),
}

fn hash(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

impl PluginService {
    pub async fn read_settings(&self, target: &Target, machines: &MachineService, file: &str) -> Result<SettingsFile> {
        let (folder, name) = place(target, file)?;
        let path = join(folder, &name);
        let Some(bytes) = read(target, machines, folder, &name).await? else {
            return Ok(SettingsFile { path, text: None, hash: String::new(), fields: None });
        };
        let hash = hash(&bytes);
        let text = String::from_utf8(bytes)
            .map_err(|_| Error::bad_request("This file is not text, so it cannot be opened here."))?;
        Ok(SettingsFile { path, hash, fields: fields(&text), text: Some(text) })
    }

    pub async fn save_settings(
        &self,
        target: &Target,
        machines: &MachineService,
        file: &str,
        loaded: &str,
        edit: SettingsEdit,
    ) -> Result<()> {
        let (folder, name) = place(target, file)?;
        let current = read(target, machines, folder, &name).await?.filter(|bytes| hash(bytes) == loaded);
        let current = current.ok_or_else(|| Error::conflict("The settings changed meanwhile. Load them again."))?;
        let content = match edit {
            SettingsEdit::Values(changes) => patched(&String::from_utf8_lossy(&current), &changes)?,
            // A plugin answers a file it cannot read with its defaults, over everything set before.
            SettingsEdit::Text(text) if fields(&text).is_none() => {
                return Err(Error::bad_request("These settings are not valid JSON."));
            }
            SettingsEdit::Text(text) => text,
        };
        if content.len() > MAX_TEXT {
            return Err(Error::bad_request("The file is too large."));
        }
        // The agent compares once more as it writes: the game may save its settings in between.
        let op = file_request::Op::Write(WriteFile {
            path: join(folder, &name),
            content: content.into_bytes(),
            expected_sha256: loaded.to_owned(),
        });
        done(target.ask(machines, op).await?)
    }
}

/// The folder and name of the settings that belong to the plugin in `file`.
fn place(target: &Target, file: &str) -> Result<(&'static str, String)> {
    let software = target.platform.software;
    let name = plugin_file(software, file)?;
    let folder = software
        .settings_folder()
        .ok_or_else(|| Error::bad_request("Plugins of this server have no settings of their own here."))?;
    Ok((folder, format!("{}.json", software.stem(&name).unwrap_or(&name))))
}

/// The file's bytes; `None` when it is not there.
async fn read(target: &Target, machines: &MachineService, folder: &str, name: &str) -> Result<Option<Vec<u8>>> {
    let mut parent = String::new();
    for part in folder.split('/').chain([name]) {
        let op = file_request::Op::List(ListFiles { path: parent.clone() });
        let file_reply::Result::List(list) = target.ask(machines, op).await? else { return Err(unexpected()) };
        let wanted = if part == name { FileKind::File } else { FileKind::Folder };
        if !list.entries.iter().any(|entry| entry.name == part && entry.kind() == wanted) {
            return Ok(None);
        }
        parent = join(&parent, part);
    }
    let op = file_request::Op::Read(ReadFile { path: parent, ..ReadFile::default() });
    match target.ask(machines, op).await? {
        file_reply::Result::Content(content) => Ok(Some(content.data)),
        _ => Err(unexpected()),
    }
}
