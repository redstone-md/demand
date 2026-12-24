//! What a version of a CurseForge pack needs: the author's files for servers when there are some, else the mods
//! its manifest names.

use std::collections::HashMap;
use std::sync::Arc;

use tokio::task::JoinSet;
use voltrs::{Error, Result};

use super::{PackService, refused};
use crate::curseforge::domain::{Class, File, Mod};
use crate::packs::domain::{
    Blocked, Manifest, Plan, PlanFile, RemoteFile, Runtime, download_allowed, mods_in, server_root,
};
use crate::packs::infrastructure::Listing;

const MANIFEST: &str = "manifest.json";
const APP_ONLY: &str = "The author of this pack lets only CurseForge's own app download it.";
const NO_MANIFEST: &str = "This version has no manifest, so Demand cannot tell what it needs.";

/// A version of a CurseForge pack, read from its archive.
pub(super) struct Version {
    file: File,
    pub archive: RemoteFile,
    pub manifest: Manifest,
    pub runtime: Runtime,
    pub entries: Vec<String>,
}

impl PackService {
    pub(super) async fn curseforge_plan(&self, project: u32, version: u32) -> Result<Plan> {
        let Version { file, archive, manifest, runtime, entries } = self.curse_version(project, version).await?;
        if let Some(plan) = self.server_files(project, &file, &runtime).await? {
            return Ok(plan);
        }
        let folder = manifest.folder();
        let packed = holds(&entries, &folder);
        let mut plan = Plan {
            runtime,
            archive: packed.then_some(archive),
            overrides: if packed { vec![folder.clone()] } else { Vec::new() },
            files: Vec::new(),
            mods: mods_in(&entries, &folder),
            left_out: Vec::new(),
            server_pack: false,
            blocked: Vec::new(),
        };
        self.add_mods(&manifest, &mut plan).await?;
        Ok(plan)
    }

    /// One version of a pack, with what its manifest says.
    pub(super) async fn curse_version(&self, project: u32, version: u32) -> Result<Version> {
        let file = self.curseforge.file(project, version).await?;
        if file.mod_id != project {
            return Err(Error::not_found());
        }
        let archive = remote(&file).ok_or_else(|| refused(APP_ONLY))?;
        let listing = self.list(&archive.url).await?;
        let manifest = Manifest::parse(&listing.text.ok_or_else(|| refused(NO_MANIFEST))?).map_err(refused)?;
        let runtime = manifest.runtime().map_err(refused)?;
        Ok(Version { file, archive, manifest, runtime, entries: listing.entries })
    }

    /// The author's archive for servers; `None` when there is none, or it holds no mods but something that would
    /// download them, which Demand does not run.
    async fn server_files(&self, project: u32, file: &File, runtime: &Runtime) -> Result<Option<Plan>> {
        let Some(id) = file.server_pack() else { return Ok(None) };
        let server = match self.curseforge.file(project, id).await {
            Ok(server) => server,
            // Deleted since.
            Err(error) if error.status() == voltrs::StatusCode::NOT_FOUND => return Ok(None),
            Err(error) => return Err(error),
        };
        let Some(archive) = remote(&server) else { return Ok(None) };
        let entries = self.list(&archive.url).await?.entries;
        Ok(server_root(&entries).map(|root| Plan {
            runtime: runtime.clone(),
            mods: mods_in(&entries, &root),
            archive: Some(archive),
            overrides: vec![root],
            files: Vec::new(),
            left_out: Vec::new(),
            server_pack: true,
            blocked: Vec::new(),
        }))
    }

    async fn list(&self, url: &str) -> Result<Listing> {
        let url = self.curseforge.direct_url(url).await?;
        self.archives.read(&url, MANIFEST).await.map_err(refused)
    }

    /// Adds the manifest's mods; those CurseForge may not hand out come from Modrinth when the author published
    /// the same file there, and are listed as blocked otherwise.
    async fn add_mods(&self, manifest: &Manifest, plan: &mut Plan) -> Result<()> {
        let wanted: Vec<_> = manifest.files.iter().filter(|file| file.required).collect();
        let ids: Vec<u32> = wanted.iter().map(|file| file.file).collect();
        let projects: Vec<u32> = wanted.iter().map(|file| file.project).collect();
        let (files, projects) =
            tokio::try_join!(self.curseforge.files_by_id(&ids), self.curseforge.projects(&projects))?;
        let projects: HashMap<u32, Mod> = projects.into_iter().map(|project| (project.id, project)).collect();
        let hashes: Vec<String> = files.values().filter_map(|file| file.sha1().map(str::to_owned)).collect();
        let twins = self.twins(&hashes).await;

        for entry in wanted {
            let project = projects.get(&entry.project);
            // Resource packs and shaders do nothing on a server.
            if project.is_some_and(|project| project.class_id.is_some_and(|class| class != Class::Mods.id())) {
                continue;
            }
            let Some(file) = files.get(&entry.file) else {
                plan.blocked.push(blocked(project, format!("{} (deleted)", entry.project)));
                continue;
            };
            let twin = file.sha1().and_then(|sha1| twins.found.get(sha1));
            if file.sha1().is_some_and(|sha1| twins.client.contains(sha1)) {
                plan.left_out.push(file.file_name.clone());
                continue;
            }
            match remote(file).or_else(|| twin.cloned()) {
                Some(remote) => {
                    plan.mods += 1;
                    plan.files.push(PlanFile {
                        path: format!("mods/{}", file.file_name),
                        file: remote,
                        optional: false,
                    });
                }
                None => plan.blocked.push(blocked(project, file.file_name.clone())),
            }
        }
        Ok(())
    }

    /// Swaps every address that needs the instance's key for the one behind it, for the agent.
    pub(super) async fn hand_over(&self, mut plan: Plan) -> Result<Plan> {
        let mut asked = JoinSet::new();
        let urls = plan.files.iter().map(|file| &file.file.url).chain(plan.archive.iter().map(|file| &file.url));
        for url in urls.cloned() {
            let curseforge = Arc::clone(&self.curseforge);
            asked.spawn(async move { curseforge.direct_url(&url).await.map(|direct| (url, direct)) });
        }
        let mut direct = HashMap::new();
        while let Some(answer) = asked.join_next().await {
            let (url, target) = answer.map_err(|_| Error::internal("looking up downloads stopped early"))??;
            direct.insert(url, target);
        }
        for file in plan.files.iter_mut().map(|file| &mut file.file).chain(plan.archive.iter_mut()) {
            if let Some(target) = direct.get(&file.url) {
                file.url.clone_from(target);
            }
        }
        Ok(plan)
    }
}

/// Whether an archive with `entries` holds anything in `folder`.
pub(super) fn holds(entries: &[String], folder: &str) -> bool {
    entries.iter().any(|entry| entry.starts_with(&format!("{folder}/")))
}

/// The file's address and digest; `None` when its author forbids downloads by other programs.
pub(super) fn remote(file: &File) -> Option<RemoteFile> {
    let url = file.url().filter(|url| download_allowed(url))?;
    // CurseForge has no SHA-512, and the agent installs nothing without a digest.
    Some(RemoteFile { url: url.to_owned(), sha512: None, sha1: Some(file.sha1()?.to_owned()), size: file.file_length })
}

pub(super) fn blocked(project: Option<&Mod>, name: String) -> Blocked {
    Blocked {
        name: project.map_or(name, |project| project.name.clone()),
        url: project.and_then(Mod::page).map(str::to_owned),
    }
}
