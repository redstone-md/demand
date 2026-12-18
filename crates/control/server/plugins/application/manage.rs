//! Changes to single jars: enable, disable, remove and upload, and what a version needs before install.

use demand_protocol::v1::{DeleteFile, RenameFile, WriteFile, file_reply, file_request};
use voltrs::{Error, Result};

use super::installed::{DISABLED, ENABLED, is_jar, unexpected};
use super::{PluginService, Target};
use crate::machines::application::MachineService;
use crate::plugins::domain::Project;
use crate::servers::application::clean_name;

/// A required dependency of a version, as the install dialog shows it.
pub struct DependencyInfo {
    pub project: Project,
    pub installed: bool,
}

/// What installing a version brings along.
pub struct DependencyPreview {
    pub items: Vec<DependencyInfo>,
    /// Required files Modrinth names only by file name; they must be installed by hand.
    pub manual: Vec<String>,
    /// Installed projects this version declares incompatible.
    pub conflicts: Vec<String>,
}

impl PluginService {
    /// Renames `X.jar` to `X.jar.disabled` or back. The server loads the change at its next start.
    pub async fn set_enabled(
        &self,
        target: &Target,
        machines: &MachineService,
        file: &str,
        enabled: bool,
    ) -> Result<()> {
        let name = jar_name(file)?;
        let base = name.strip_suffix(DISABLED).or_else(|| name.strip_suffix(ENABLED)).unwrap_or(&name);
        let to = if enabled { format!("{base}{ENABLED}") } else { format!("{base}{DISABLED}") };
        if to == name {
            return Ok(());
        }
        let op = file_request::Op::Rename(RenameFile { from: target.path(&name), to: target.path(&to) });
        done(target.ask(machines, op).await?)
    }

    pub async fn remove(&self, target: &Target, machines: &MachineService, file: &str) -> Result<()> {
        let path = target.path(&jar_name(file)?);
        done(target.ask(machines, file_request::Op::Delete(DeleteFile { path })).await?)
    }

    /// Writes an uploaded jar into the content folder, replacing one of the same name.
    pub async fn upload(&self, target: &Target, machines: &MachineService, file: &str, content: Vec<u8>) -> Result<()> {
        let name = clean_name("file", file)?;
        if !name.ends_with(ENABLED) {
            return Err(Error::validation([("file", "Only .jar files can be uploaded here")]));
        }
        let op = file_request::Op::Write(WriteFile { path: target.path(&name), content });
        done(target.ask(machines, op).await?)
    }

    /// The required dependencies of a version, which of them are installed, and conflicts.
    pub async fn dependencies(
        &self,
        target: &Target,
        machines: &MachineService,
        version: &str,
    ) -> Result<DependencyPreview> {
        let version = self.catalog.version(version).await?;
        let installed = self.installed(target, machines).await?;
        let mut ids: Vec<String> = version.required().filter_map(|dependency| dependency.project_id.clone()).collect();
        ids.dedup();
        let projects = if ids.is_empty() { Vec::new() } else { self.catalog.projects(&ids).await? };
        let items = projects
            .into_iter()
            .map(|project| DependencyInfo { installed: installed.of_project(&project.id).is_some(), project })
            .collect();
        let manual = version
            .required()
            .filter(|dependency| dependency.project_id.is_none())
            .filter_map(|dependency| dependency.file_name.clone())
            .collect();
        let conflicts = version
            .dependencies
            .iter()
            .filter(|dependency| dependency.dependency_type == "incompatible")
            .filter_map(|dependency| installed.of_project(dependency.project_id.as_deref()?))
            .map(|item| item.project.as_ref().map_or_else(|| item.file_name.clone(), |project| project.title.clone()))
            .collect();
        Ok(DependencyPreview { items, manual, conflicts })
    }
}

/// A jar of the content folder, by its plain name.
fn jar_name(file: &str) -> Result<String> {
    let name = clean_name("file", file)?;
    if !is_jar(&name) {
        return Err(Error::bad_request("Only .jar files are managed here."));
    }
    Ok(name)
}

fn done(result: file_reply::Result) -> Result<()> {
    match result {
        file_reply::Result::Done(_) => Ok(()),
        _ => Err(unexpected()),
    }
}
