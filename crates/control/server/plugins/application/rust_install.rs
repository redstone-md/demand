//! Installs of Rust plugins from uMod. The control plane fetches the files itself: they are small, and it reads in
//! their source which other plugins they need.

use std::sync::Arc;

use demand_protocol::v1::{FileKind, ListFiles, MakeFolder, WriteFile, file_reply, file_request};
use voltrs::{Error, Result};

use super::install::{InstallRequest, MAX_DEPENDENCIES, TOO_MANY, outcome};
use super::installed::{InstalledList, unexpected};
use super::manage::done;
use super::rust::{named, unknown};
use super::{PluginService, Target};
use crate::machines::application::MachineService;
use crate::plugins::domain::UmodPlugin;
use crate::plugins::infrastructure::Download;
use crate::servers::application::join;

/// One step of an install.
enum Step {
    Write(Arc<UmodPlugin>, Download),
    /// The server has it, disabled, in this file: it is the owner's own, so it is only enabled.
    Enable(String),
}

/// What is left to do for one plugin while its install is planned.
enum Todo {
    Look(String),
    Add(Step),
}

impl PluginService {
    pub(super) async fn run_rust(
        &self,
        job: u64,
        machines: &MachineService,
        target: &Target,
        request: &InstallRequest,
    ) -> Result<String> {
        let plugin = self.umod.plugin(&request.project).await?.ok_or_else(unknown)?;
        self.jobs.titled(job, &plugin.title);
        let installed = self.installed(target, machines).await?;
        if named(target, &installed, &plugin.name).is_some_and(|item| item.project.is_none()) {
            return Err(Error::bad_request(format!(
                "{} is on this server already, by another author. Remove it first.",
                plugin.file_name()
            )));
        }
        let version = plugin.latest_release_version.clone().unwrap_or_default();
        self.jobs.progress(job, 25, format!("Downloading {version}"));
        let main = self.umod.download(&plugin).await?;
        let needs = if request.dependencies { main.source.requires.clone() } else { Vec::new() };
        let steps = self.plan(target, &installed, &plugin.name, needs).await?;
        let count = steps.iter().filter(|step| matches!(step, Step::Write(..))).count();
        self.make_folder(machines, target).await?;
        let mut written = 0;
        for step in steps {
            match step {
                Step::Enable(file) => self.set_enabled(target, machines, &file, true).await?,
                Step::Write(part, file) => {
                    written += 1;
                    self.jobs.progress(job, 60, format!("Installing dependency {written} of {count}"));
                    self.write_plugin(machines, target, part.file_name(), file).await?;
                }
            }
        }
        self.jobs.progress(job, 85, "Downloaded");
        // An update of a disabled plugin leaves it disabled.
        let present = named(target, &installed, &plugin.name).map(|item| item.file_name.clone());
        self.write_plugin(machines, target, present.unwrap_or_else(|| plugin.file_name()), main).await?;
        Ok(outcome(&plugin.title, &version, count))
    }

    /// What to do before `plugin`, which needs `names`, can load: every plugin after those it needs itself, for the
    /// game refuses to load one without them.
    async fn plan(
        &self,
        target: &Target,
        installed: &InstalledList,
        plugin: &str,
        names: Vec<String>,
    ) -> Result<Vec<Step>> {
        let mut steps = Vec::new();
        let mut downloads = 0;
        let mut seen = vec![plugin.to_lowercase()];
        let mut todo: Vec<_> = names.into_iter().map(Todo::Look).collect();
        while let Some(next) = todo.pop() {
            let name = match next {
                Todo::Look(name) if !seen.contains(&name.to_lowercase()) => name,
                Todo::Look(_) => continue,
                Todo::Add(step) => {
                    steps.push(step);
                    continue;
                }
            };
            seen.push(name.to_lowercase());
            let needs = if let Some(item) = named(target, installed, &name) {
                if !item.enabled {
                    todo.push(Todo::Add(Step::Enable(item.file_name.clone())));
                }
                let source = item.source.as_ref().ok_or_else(|| {
                    Error::bad_request(format!(
                        "Could not read what the installed plugin {name} needs. Try again, or install without dependencies."
                    ))
                })?;
                source.requires.clone()
            } else {
                downloads += 1;
                if downloads > MAX_DEPENDENCIES {
                    return Err(Error::bad_request(TOO_MANY));
                }
                let plugin = self.umod.plugin(&name).await?.ok_or_else(|| {
                    Error::bad_request(format!(
                        "It needs the plugin {name}, which uMod does not have. Upload it first."
                    ))
                })?;
                let file = self.umod.download(&plugin).await?;
                let needs = file.source.requires.clone();
                todo.push(Todo::Add(Step::Write(plugin, file)));
                needs
            };
            // On top of the step, so they are done before it.
            todo.extend(needs.into_iter().map(Todo::Look));
        }
        Ok(steps)
    }

    /// The framework makes its folder at its first start; a plugin may be installed before.
    async fn make_folder(&self, machines: &MachineService, target: &Target) -> Result<()> {
        let mut parent = String::new();
        for name in target.folder().split('/') {
            let op = file_request::Op::List(ListFiles { path: parent.clone() });
            let file_reply::Result::List(list) = target.ask(machines, op).await? else { return Err(unexpected()) };
            parent = join(&parent, name);
            if !list.entries.iter().any(|entry| entry.name == name && entry.kind() == FileKind::Folder) {
                let op = file_request::Op::MakeFolder(MakeFolder { path: parent.clone() });
                done(target.ask(machines, op).await?)?;
            }
        }
        Ok(())
    }

    async fn write_plugin(
        &self,
        machines: &MachineService,
        target: &Target,
        name: String,
        file: Download,
    ) -> Result<()> {
        let write = WriteFile { path: target.path(&name), content: file.bytes, ..WriteFile::default() };
        done(target.ask(machines, file_request::Op::Write(write)).await?)
    }
}
