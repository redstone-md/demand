//! Rust plugins from uMod: what the installed ones are, what a plugin needs, and installs. The control plane fetches
//! the files itself: they are small, and it reads in their source which other plugins they need.

use std::sync::Arc;

use demand_protocol::v1::{ReadFile, WriteFile, file_reply, file_request};
use futures_util::{FutureExt, StreamExt, stream};
use sha1::{Digest, Sha1};
use voltrs::{Error, Result, log};

use super::install::{InstallRequest, MAX_DEPENDENCIES, TOO_MANY, outcome};
use super::installed::{Installed, InstalledList};
use super::manage::{DependencyInfo, DependencyPreview, done};
use super::{PluginService, Target};
use crate::machines::application::MachineService;
use crate::plugins::domain::{PluginSource, Project, UmodPlugin, Version, newer};
use crate::plugins::infrastructure::{Download, Umod};

/// Questions to uMod and the agent at a time, for a server with many plugins.
const AT_ONCE: usize = 8;

/// The plugin that `installed` counts as: the class name of the file.
fn stem<'a>(target: &Target, item: &'a Installed) -> &'a str {
    target.platform.software.stem(&item.file_name).unwrap_or(&item.file_name)
}

fn named<'a>(target: &Target, installed: &'a InstalledList, name: &str) -> Option<&'a Installed> {
    installed.items.iter().find(|item| stem(target, item).eq_ignore_ascii_case(name))
}

fn unknown() -> Error {
    Error::bad_request("uMod has no such plugin for Rust.")
}

impl PluginService {
    pub fn umod(&self) -> &Umod {
        &self.umod
    }

    /// Fills in each plugin's source, version, project and update.
    pub(super) async fn describe_rust(
        &self,
        target: &Target,
        machines: &MachineService,
        items: &mut [Installed],
    ) -> Result<()> {
        let asked = items.iter().map(|item| {
            let (name, sha1, file) = (stem(target, item).to_owned(), item.sha1.clone(), item.file_name.clone());
            async move {
                let source = self.source(target, machines, &name, &file, sha1.as_deref()).await;
                (source, self.umod.plugin(&name).await)
            }
            .boxed()
        });
        let asked: Vec<_> = asked.collect();
        let found: Vec<_> = stream::iter(asked).buffered(AT_ONCE).collect().await;
        let mut failure = None;
        for (item, (source, record)) in items.iter_mut().zip(found) {
            let record = record.unwrap_or_else(|error| {
                failure = Some(error);
                None
            });
            identify(item, stem(target, item).to_owned(), source, record.as_deref());
        }
        failure.map_or(Ok(()), Err)
    }

    /// What the source of an installed plugin tells; `None` when it cannot be read.
    async fn source(
        &self,
        target: &Target,
        machines: &MachineService,
        name: &str,
        file: &str,
        sha1: Option<&str>,
    ) -> Option<Arc<PluginSource>> {
        if let Some(known) = sha1.and_then(|sha1| self.sources.get(sha1)) {
            return Some(known);
        }
        let op = file_request::Op::Read(ReadFile { path: target.path(file), ..ReadFile::default() });
        match target.ask(machines, op).await {
            Ok(file_reply::Result::Content(content)) => {
                let source = Arc::new(PluginSource::read(name, &String::from_utf8_lossy(&content.data)));
                self.sources.insert(hex::encode(Sha1::digest(&content.data)), source.clone());
                Some(source)
            }
            Ok(_) => None,
            Err(error) => {
                log::warn(&format!("the source of {file} on server {}: {}", target.server_id, error.message()));
                None
            }
        }
    }

    /// What the newest version of a plugin needs. Its source tells, so it is fetched here already.
    pub(super) async fn rust_dependencies(
        &self,
        target: &Target,
        machines: &MachineService,
        version: &str,
    ) -> Result<DependencyPreview> {
        let name = version.split('@').next().unwrap_or(version);
        let plugin = self.umod.plugin(name).await?.ok_or_else(unknown)?;
        let source = self.umod.download(&plugin).await?.source;
        let installed = self.installed(target, machines).await?;
        let mut manual = Vec::new();
        let mut items = Vec::new();
        for (name, record) in self.records(&source.requires).await {
            match record? {
                Some(plugin) => items.push(info(target, &installed, &plugin)),
                None if named(target, &installed, &name).is_none() => manual.push(format!("{name}.cs")),
                None => {}
            }
        }
        // A plugin uMod does not have is no help here: nobody could install it from this dialog.
        let works_with = self
            .records(&source.works_with)
            .await
            .into_iter()
            .filter_map(|(_, record)| Some(info(target, &installed, record.ok()??.as_ref())))
            .collect();
        Ok(DependencyPreview { items, manual, conflicts: Vec::new(), works_with })
    }

    async fn records(&self, names: &[String]) -> Vec<(String, Result<Option<Arc<UmodPlugin>>>)> {
        let asked: Vec<_> =
            names.iter().map(|name| async move { (name.clone(), self.umod.plugin(name).await) }.boxed()).collect();
        stream::iter(asked).buffered(AT_ONCE).collect().await
    }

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
        let mut plan = vec![(plugin.clone(), main)];
        let asleep = if request.dependencies { self.needed(target, &installed, &mut plan).await? } else { Vec::new() };
        // What a plugin needs goes first: without it the game refuses to load the plugin.
        let count = plan.len() - 1;
        for (index, (part, file)) in plan.into_iter().enumerate().rev() {
            if index > 0 {
                self.jobs.progress(job, 60, format!("Installing dependency {} of {count}", count - index + 1));
            } else {
                self.jobs.progress(job, 85, "Downloaded");
                for file in asleep.iter().rev() {
                    self.set_enabled(target, machines, file, true).await?;
                }
            }
            let present = named(target, &installed, &part.name);
            self.write_plugin(machines, target, &part, file, present).await?;
        }
        Ok(outcome(&plugin.title, &version, count))
    }

    /// Adds to `plan` the plugins its first one requires and the server does not have, theirs included. Returns the
    /// files of those it has disabled: they are the owner's own, so they are only enabled.
    async fn needed(
        &self,
        target: &Target,
        installed: &InstalledList,
        plan: &mut Vec<(Arc<UmodPlugin>, Download)>,
    ) -> Result<Vec<String>> {
        let mut asleep = Vec::new();
        let mut seen = vec![plan[0].0.name.to_lowercase()];
        let mut names = plan[0].1.source.requires.clone();
        while let Some(name) = names.pop() {
            if seen.contains(&name.to_lowercase()) {
                continue;
            }
            seen.push(name.to_lowercase());
            if let Some(item) = named(target, installed, &name) {
                if !item.enabled {
                    asleep.push(item.file_name.clone());
                    names.extend(item.source.iter().flat_map(|source| source.requires.clone()));
                }
                continue;
            }
            if plan.len() > MAX_DEPENDENCIES {
                return Err(Error::bad_request(TOO_MANY));
            }
            let plugin = self.umod.plugin(&name).await?.ok_or_else(|| {
                Error::bad_request(format!("It needs the plugin {name}, which uMod does not have. Upload it first."))
            })?;
            let file = self.umod.download(&plugin).await?;
            names.extend(file.source.requires.clone());
            plan.push((plugin, file));
        }
        Ok(asleep)
    }

    /// Writes one plugin's file. An update of a disabled plugin leaves it disabled.
    async fn write_plugin(
        &self,
        machines: &MachineService,
        target: &Target,
        plugin: &UmodPlugin,
        file: Download,
        present: Option<&Installed>,
    ) -> Result<()> {
        let name = present.map_or_else(|| plugin.file_name(), |item| item.file_name.clone());
        let op = file_request::Op::Write(WriteFile { path: target.path(&name), content: file.bytes });
        done(target.ask(machines, op).await?)
    }
}

fn info(target: &Target, installed: &InstalledList, plugin: &UmodPlugin) -> DependencyInfo {
    DependencyInfo { installed: named(target, installed, &plugin.name).is_some(), project: plugin.project() }
}

/// Tells what `item` is from its source and from uMod's record of that name. Paid plugins and ones changed by hand
/// can share a name with one on uMod, so an update is offered only for the same author.
fn identify(item: &mut Installed, name: String, source: Option<Arc<PluginSource>>, record: Option<&UmodPlugin>) {
    let newest = record.map(UmodPlugin::version);
    let same_file = record
        .and_then(|plugin| plugin.latest_release_version_checksum.as_deref())
        .zip(item.sha1.as_deref())
        .is_some_and(|(latest, own)| latest.eq_ignore_ascii_case(own));
    let own = source.as_deref().map(|source| source.version.clone()).unwrap_or_default();
    let author = source.as_deref().map(|source| source.author.clone()).unwrap_or_default();
    if let Some(plugin) = record.filter(|plugin| same_file || plugin.is_by(&author)) {
        item.project = Some(plugin.project());
        item.update = newest.clone().filter(|latest| !same_file && newer(&latest.version_number, &own));
    } else if let Some(source) = source.as_deref().filter(|source| !source.title.is_empty()) {
        item.version = Some(local_version(&name, &source.version));
    }
    if item.project.is_some() {
        item.version = if same_file { newest } else { Some(local_version(&name, &own)) };
    }
    item.source = source;
}

fn local_version(name: &str, number: &str) -> Version {
    Version {
        id: format!("{name}@{number}"),
        project_id: name.to_owned(),
        name: String::new(),
        version_number: number.to_owned(),
        changelog: None,
        dependencies: Vec::new(),
        game_versions: Vec::new(),
        version_type: "release".into(),
        loaders: Vec::new(),
        date_published: String::new(),
        downloads: 0,
        files: Vec::new(),
    }
}

/// A plugin's page in the catalog, as the install dialog asks for it.
pub fn page(plugin: &UmodPlugin) -> (Project, Vec<Version>) {
    (plugin.project(), vec![plugin.version()])
}
