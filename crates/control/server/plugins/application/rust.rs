//! Rust plugins from uMod: what the installed ones are, and what a plugin needs.

use std::sync::Arc;

use demand_protocol::v1::{ReadFile, file_reply, file_request};
use futures_util::{FutureExt, StreamExt, stream};
use sha1::{Digest, Sha1};
use voltrs::{Error, Result, log};

use super::installed::{Installed, InstalledList, unexpected};
use super::manage::{DependencyInfo, DependencyPreview};
use super::{PluginService, Target};
use crate::machines::application::MachineService;
use crate::plugins::domain::{PluginSource, Project, UmodPlugin, Version, newer};
use crate::plugins::infrastructure::{MAX_SOURCE, Umod};

/// Questions to uMod and the agent at a time, for a server with many plugins.
const AT_ONCE: usize = 8;
/// What the agent reads of a file at once.
const PART: usize = 1 << 20;

/// The plugin that `installed` counts as: the class name of the file.
fn stem<'a>(target: &Target, item: &'a Installed) -> &'a str {
    target.platform.software.stem(&item.file_name).unwrap_or(&item.file_name)
}

pub(super) fn named<'a>(target: &Target, installed: &'a InstalledList, name: &str) -> Option<&'a Installed> {
    installed.items.iter().find(|item| stem(target, item).eq_ignore_ascii_case(name))
}

pub(super) fn unknown() -> Error {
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
        // The name counts too: only permissions that start with it are the plugin's.
        let key = |sha1: &str| format!("{name}/{sha1}");
        if let Some(known) = sha1.and_then(|sha1| self.sources.get(&key(sha1))) {
            return Some(known);
        }
        match text(target, machines, file).await {
            Ok(text) => {
                let source = Arc::new(PluginSource::read(name, &String::from_utf8_lossy(&text)));
                self.sources.insert(key(&hex::encode(Sha1::digest(&text))), source.clone());
                Some(source)
            }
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
}

/// An installed plugin's file, in the parts of 1 MiB the agent reads at once.
async fn text(target: &Target, machines: &MachineService, file: &str) -> Result<Vec<u8>> {
    let mut data = Vec::new();
    loop {
        let op = file_request::Op::Read(ReadFile { path: target.path(file), part: true, offset: data.len() as u64 });
        let file_reply::Result::Content(part) = target.ask(machines, op).await? else { return Err(unexpected()) };
        data.extend_from_slice(&part.data);
        if data.len() > MAX_SOURCE {
            return Err(Error::bad_request("The plugin's file is too large to read."));
        }
        if part.data.len() < PART {
            return Ok(data);
        }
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
