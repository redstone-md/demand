//! Installs and updates: pick the version, add its required dependencies, and have the agent download each
//! file with its digest checked. Each install is a background job; installs on one server run in turn.

use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

use demand_protocol::v1::{DownloadFile, file_reply, file_request};
use voltrs::{Error, Result, log};

use super::installed::{InstalledList, unexpected};
use super::{PluginJob, PluginService, Target};
use crate::machines::application::MachineService;
use crate::plugins::domain::{Platform, Project, Version, default_version, safe_file_name};

/// Upper bound on dependencies resolved for one install, against cycles and runaway trees.
pub const MAX_DEPENDENCIES: usize = 32;

pub const TOO_MANY: &str = "This project needs too many dependencies to install them automatically.";
/// The largest file an install fetches.
pub const MAX_DOWNLOAD: u64 = 256 << 20;
/// How long the agent may take to fetch one file.
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(600);

/// What the operator asked to install.
pub struct InstallRequest {
    /// Project id or slug.
    pub project: String,
    /// A version id; `None` picks one by the default rule.
    pub version: Option<String>,
    /// Also install the version's required dependencies.
    pub dependencies: bool,
}

/// What a finished install says.
pub fn outcome(title: &str, version: &str, added: usize) -> String {
    match added {
        0 => format!("Installed {title} {version}"),
        1 => format!("Installed {title} {version} with 1 dependency"),
        _ => format!("Installed {title} {version} with {added} dependencies"),
    }
}

impl PluginService {
    /// Registers an install job and returns it with the work to spawn.
    pub fn install(
        self: Arc<Self>,
        machines: Arc<MachineService>,
        target: Target,
        request: InstallRequest,
    ) -> Result<(PluginJob, impl Future<Output = ()> + Send + 'static)> {
        if self.jobs.running(&target.server_id, &request.project) {
            return Err(Error::conflict("This project is being installed already."));
        }
        let job = self.jobs.open(&target.server_id, &request.project);
        let id = job.id;
        let work = async move {
            let outcome = self.run(id, &machines, &target, &request).await;
            if let Err(error) = &outcome {
                log::warn(&format!(
                    "install of {} on server {} failed: {}",
                    request.project,
                    target.server_id,
                    error.message()
                ));
            }
            self.jobs.finish(id, outcome);
        };
        Ok((job, work))
    }

    async fn run(
        &self,
        job: u64,
        machines: &MachineService,
        target: &Target,
        request: &InstallRequest,
    ) -> Result<String> {
        let queue = self.queue(&target.server_id);
        let _turn = queue.lock().await;
        self.jobs.progress(job, 10, "Resolving versions");
        if target.platform.software.is_rust() {
            return self.run_rust(job, machines, target, request).await;
        }
        let platform = &target.platform;
        let project = self.catalog.project(&request.project).await?;
        self.jobs.titled(job, &project.title);
        let chosen = self.chosen(&project, request.version.as_deref(), platform).await?;
        let installed = self.installed(target, machines).await?;
        let mut plan = vec![chosen.clone()];
        if request.dependencies {
            plan.extend(self.dependencies_of(&chosen, platform, &installed).await?);
        }
        let mut added = 0;
        for (index, version) in plan.iter().enumerate() {
            // The main file maps onto 15-90 %; dependencies follow without moving the bar.
            if index == 0 {
                self.jobs.progress(job, 15, format!("Downloading {}", version.version_number));
            } else {
                self.jobs.progress(job, 92, format!("Installing dependency {index} of {}", plan.len() - 1));
            }
            if self.put(machines, target, version, &installed).await? && index > 0 {
                added += 1;
            }
            if index == 0 {
                self.jobs.progress(job, 90, "Downloaded");
            }
        }
        self.jobs.progress(job, 95, "Finishing");
        Ok(outcome(&project.title, &chosen.version_number, added))
    }

    /// The version to install: the one named, which must belong to the project, or the default pick.
    async fn chosen(&self, project: &Project, version: Option<&str>, platform: &Platform) -> Result<Version> {
        if project.server_side == "unsupported" {
            return Err(Error::bad_request(format!("{} runs only on clients, not on servers.", project.title)));
        }
        let chosen = match version {
            Some(id) => self.catalog.version(id).await?,
            None => {
                let versions = self.catalog.versions(&project.id, platform.software.loaders()).await?;
                default_version(&versions, None, platform).cloned().ok_or_else(|| {
                    Error::bad_request(format!(
                        "No version of {} runs on {}.",
                        project.title,
                        platform.software.label()
                    ))
                })?
            }
        };
        if chosen.project_id != project.id {
            return Err(Error::bad_request("That version belongs to another project."));
        }
        if !platform.accepts(&chosen.loaders) {
            return Err(Error::bad_request(format!(
                "This version is made for {}, which {} cannot load.",
                chosen.loaders.join(", "),
                platform.software.label()
            )));
        }
        Ok(chosen)
    }

    /// Required dependencies, transitive ones included, one version per project. Fails when one cannot be
    /// resolved, so a project is never installed without a library it needs. Those that run here already stay
    /// as they are: a newer one can need a newer loader than the server has.
    async fn dependencies_of(
        &self,
        version: &Version,
        platform: &Platform,
        installed: &InstalledList,
    ) -> Result<Vec<Version>> {
        let mut found: Vec<Version> = Vec::new();
        let mut index = 0;
        loop {
            let parent = if index == 0 { version } else { &found[index - 1] };
            let mut next = Vec::new();
            for dependency in parent.required() {
                let Some(project_id) = dependency.project_id.as_deref() else { continue };
                let known = project_id == version.project_id
                    || found.iter().chain(&next).any(|known: &Version| known.project_id == project_id)
                    || installed.runs(project_id, platform);
                if known {
                    continue;
                }
                if found.len() + next.len() >= MAX_DEPENDENCIES {
                    return Err(Error::bad_request(TOO_MANY));
                }
                let resolved = self.dependency_version(project_id, dependency.version_id.as_deref(), platform).await?;
                next.push(resolved.ok_or_else(|| {
                    Error::bad_request(format!(
                        "A required dependency ({project_id}) has no version for {}.",
                        platform.software.label()
                    ))
                })?);
            }
            found.extend(next);
            if index == found.len() {
                return Ok(found);
            }
            index += 1;
        }
    }

    /// The pinned version if it runs here, else the newest compatible one.
    async fn dependency_version(
        &self,
        project_id: &str,
        pinned: Option<&str>,
        platform: &Platform,
    ) -> Result<Option<Version>> {
        if let Some(id) = pinned {
            let version = self.catalog.version(id).await?;
            if platform.accepts(&version.loaders) && version.project_id == project_id {
                return Ok(Some(version));
            }
        }
        let versions = self.catalog.versions(project_id, platform.software.loaders()).await?;
        Ok(default_version(&versions, None, platform).cloned())
    }

    /// Has the agent download one version's file, replacing the project's older file. Returns whether
    /// anything changed: the exact version already present is left alone.
    async fn put(
        &self,
        machines: &MachineService,
        target: &Target,
        version: &Version,
        installed: &InstalledList,
    ) -> Result<bool> {
        let current = installed.of_project(&version.project_id);
        if current.and_then(|item| item.version.as_ref()).is_some_and(|present| present.id == version.id) {
            return Ok(false);
        }
        let file =
            version.primary_file().ok_or_else(|| Error::bad_request("This version has no downloadable file."))?;
        if !safe_file_name(&file.filename) {
            return Err(Error::bad_request("This version's file name is not allowed."));
        }
        if file.size > MAX_DOWNLOAD {
            return Err(Error::bad_request("This file is too large to install here."));
        }
        let path = target.path(&file.filename);
        let replace = current.map(|item| target.path(&item.file_name)).filter(|old| *old != path).unwrap_or_default();
        let download = DownloadFile {
            path,
            url: file.url.clone(),
            sha512: file.hashes.sha512.clone().unwrap_or_default(),
            sha1: file.hashes.sha1.clone().unwrap_or_default(),
            max_bytes: MAX_DOWNLOAD,
            replace,
        };
        let op = file_request::Op::Download(download);
        match machines.file_within(&target.machine_id, &target.server_id, op, DOWNLOAD_TIMEOUT).await? {
            file_reply::Result::Done(_) => Ok(true),
            _ => Err(unexpected()),
        }
    }
}
