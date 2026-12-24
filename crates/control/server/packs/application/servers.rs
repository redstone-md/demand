//! Servers made from packs: what a new one gets, moving one to another version, and the files its agent installs
//! at the start.

use std::collections::BTreeMap;
use std::sync::PoisonError;

use async_trait::async_trait;
use demand_protocol::v1::Pack;
use voltrs::{Result, StatusCode, log};

use super::{PackService, refused};
use crate::machines::application::{Hold, StopObserver};
use crate::machines::domain::RunPhase;
use crate::packs::domain::{PackSource, PackVersion, Plan, ServerPack};
use crate::servers::domain::{PackDirectory, Server};

/// Versions looked through for an update.
const RECENT_PAGES: usize = 2;
const NAMED: usize = 5;

/// A version ready to become a server, or the next version of one.
pub struct Prepared {
    pub pack: ServerPack,
    pub memory_mb: u32,
    /// The built-in egg it runs on.
    pub egg: &'static str,
    pub variables: BTreeMap<String, String>,
}

impl PackService {
    /// Looks a version up and makes sure it can be installed, before anything is created or changed.
    pub async fn prepare(&self, source: PackSource, project: &str, version: &str) -> Result<Prepared> {
        let plan = self.plan(source, project, version).await?;
        installable(&plan)?;
        let (title, version_name) = self.names(source, project, version).await?;
        let memory_mb = plan.memory_mb();
        let (egg, variables) = plan.software();
        let pack = ServerPack {
            server_id: String::new(),
            source,
            // Another file is another project: nothing ties two uploads together.
            project: if source == PackSource::File { version } else { project }.to_owned(),
            version: version.to_owned(),
            title,
            version_name,
            runtime: plan.runtime,
            installed_on: None,
        };
        Ok(Prepared { pack, memory_mb, egg, variables })
    }

    async fn names(&self, source: PackSource, project: &str, version: &str) -> Result<(String, String)> {
        match source {
            PackSource::Modrinth => {
                let catalog = self.plugins.catalog();
                let (project, version) = tokio::try_join!(catalog.project(project), catalog.version(version))?;
                Ok((project.title, version.version_number))
            }
            PackSource::Curseforge => {
                let (project, version) = (super::curse::number(project)?, super::curse::number(version)?);
                let (project, file) =
                    tokio::try_join!(self.curseforge.project(project), self.curseforge.file(project, version))?;
                Ok((project.name, super::curse::name(&file)))
            }
            PackSource::Ftb => self.ftb_names(project, version).await,
            PackSource::Technic => self.technic_names(project).await,
            PackSource::File => self.file_about(version).await.map(|about| (about.name, about.version_id)),
        }
    }

    pub async fn of_server(&self, server_id: &str) -> Result<Option<ServerPack>> {
        self.packs.get(server_id).await
    }

    /// Makes `pack` the pack of a server; its next start installs it.
    pub async fn assign(&self, pack: ServerPack, server_id: &str) -> Result<()> {
        self.packs.save(&ServerPack { server_id: server_id.to_owned(), installed_on: None, ..pack }).await
    }

    pub async fn forget(&self, server_id: &str) -> Result<()> {
        self.started().remove(server_id);
        self.packs.delete(server_id).await
    }

    /// Looks for a newer version. A pack is often published for several game versions at once, so only versions
    /// for the installed game and loader count, and only releases unless the installed one is none.
    pub async fn update_for(&self, pack: &ServerPack) -> Result<Option<PackVersion>> {
        let mut versions = Vec::new();
        for page in 0..RECENT_PAGES {
            let slice = self.versions(pack.source, &pack.project, page).await?;
            versions.extend(slice.items);
            if !slice.more || versions.iter().any(|version| version.id == pack.version) {
                break;
            }
        }
        let at = versions.iter().position(|version| version.id == pack.version);
        let stable = at.is_none_or(|at| versions[at].channel == "release");
        let fits = |version: &&PackVersion| {
            (version.loaders.is_empty() || version.loaders.contains(&pack.runtime.loader))
                && version.game_versions.contains(&pack.runtime.game_version)
                && (!stable || version.channel == "release")
        };
        // The installed version is not listed any more, or is old: whatever fits then is newer.
        Ok(versions[..at.unwrap_or(versions.len())].iter().find(fits).cloned())
    }

    /// Whether the run of the server that goes on now was started with `version`.
    pub fn starts(&self, server_id: &str, version: &str) -> bool {
        self.started().get(server_id).is_some_and(|started| started == version)
    }

    fn started(&self) -> std::sync::MutexGuard<'_, std::collections::HashMap<String, String>> {
        self.started.lock().unwrap_or_else(PoisonError::into_inner)
    }

    async fn files(&self, pack: &ServerPack) -> Result<Pack> {
        let plan = self.plan(pack.source, &pack.project, &pack.version).await?;
        installable(&plan)?;
        // The loader is the one the server was set up with, which the installer already knows.
        let plan = Plan { runtime: pack.runtime.clone(), ..plan };
        Ok(self.hand_over(plan).await?.wire(pack.id(), pack.label()))
    }
}

#[async_trait]
impl PackDirectory for PackService {
    async fn pack_for(&self, server: &Server, machine_id: &str) -> Result<Option<Pack>> {
        let Some(pack) = self.packs.get(&server.id).await? else { return Ok(None) };
        self.started().insert(server.id.clone(), pack.version.clone());
        if pack.source == PackSource::Technic {
            // The egg's installer has the archive's address; Technic itself only knows the newest version.
            let plan = Plan { installer: Some(String::new()), ..Plan::of(pack.runtime.clone()) };
            return Ok(Some(plan.wire(pack.id(), pack.label())));
        }
        let unresolved = Pack {
            id: pack.id(),
            title: pack.label(),
            loader: pack.runtime.label(),
            unresolved: true,
            ..Pack::default()
        };
        if pack.installed_on.as_deref() == Some(machine_id) {
            return Ok(Some(unresolved));
        }
        match self.files(&pack).await {
            Ok(files) => Ok(Some(files)),
            // The source is down; a machine that has this version, such as after a restart of Demand, still starts.
            Err(error) if error.status() == StatusCode::BAD_GATEWAY => {
                log::warn(&format!("server {}: its modpack could not be looked up: {}", server.id, error.message()));
                Ok(Some(unresolved))
            }
            Err(error) => Err(error),
        }
    }
}

/// Learns from the phases a server goes through whether its pack got installed.
pub struct InstallWatch(pub std::sync::Arc<PackService>);

impl StopObserver for InstallWatch {
    fn stopped(&self, machine_id: &str, server_id: &str, before: RunPhase, _after: RunPhase, hold: Hold) {
        let Some(version) = self.0.started().remove(server_id) else { return };
        let (service, machine, server) = (self.0.clone(), machine_id.to_owned(), server_id.to_owned());
        // A server that got past Installing has its pack; one that did not has to be sent the files again.
        let installed = before != RunPhase::Installing;
        tokio::spawn(async move {
            let machine = installed.then_some(machine.as_str());
            if let Err(error) = service.packs.mark_installed(&server, &version, machine).await {
                log::warn(&format!("server {server}: {}", error.message()));
            }
            drop(hold);
        });
    }
}

fn installable(plan: &Plan) -> Result<()> {
    if plan.blocked.is_empty() {
        return Ok(());
    }
    let names: Vec<&str> = plan.blocked.iter().take(NAMED).map(|mod_| mod_.name.as_str()).collect();
    let more = plan.blocked.len().saturating_sub(NAMED);
    let more = if more > 0 { format!(" and {more} more") } else { String::new() };
    Err(refused(format!("Only CurseForge's own app may download these mods: {}{more}.", names.join(", "))))
}

impl ServerPack {
    fn label(&self) -> String {
        format!("{} {}", self.title, self.version_name)
    }
}
