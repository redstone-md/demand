//! The files of a server's pack that a player's game needs, client-only mods included.

use std::collections::{HashMap, HashSet};

use voltrs::{Error, Result};

use super::curse_plan::{blocked, holds, remote};
use super::{PackService, curse, refused};
use crate::curseforge::domain::{Class, Mod};
use crate::packs::domain::{
    ClientFile, ClientPack, Manifest, MissingFile, Origin, PackSource, Plan, RemoteFile, ServerPack, Side,
};

const TECHNIC: &str = "Technic hands its packs out only to its own launcher. Players install this pack there.";

impl PackService {
    /// What a player needs to join a server that runs `pack`.
    pub async fn client_pack(&self, pack: &ServerPack) -> Result<ClientPack> {
        let mut client = match pack.source {
            PackSource::Modrinth => listed(self.modrinth_files(&pack.project, &pack.version, Side::Client).await?),
            PackSource::Curseforge => {
                self.curseforge_client(curse::number(&pack.project)?, curse::number(&pack.version)?).await?
            }
            // The launcher takes FTB's own list, which already has the SHA-256 of every file.
            PackSource::Ftb => return Err(Error::not_found()),
            PackSource::Technic => return Err(refused(TECHNIC)),
            PackSource::File => listed(self.file_files(&pack.version, Side::Client).await?),
        };
        client.id = pack.id();
        // The server runs the loader it was set up with.
        client.runtime = pack.runtime.clone();
        Ok(client)
    }

    /// An address anyone can load `origin`'s file from right now.
    pub async fn address_of(&self, origin: Origin, known: &str) -> Result<String> {
        let Origin::Curseforge { project, file } = origin else { return Ok(known.to_owned()) };
        let file = self.curseforge.file(project, file).await?;
        let remote = remote(&file).ok_or_else(|| refused("CurseForge does not hand out this file any more."))?;
        self.curseforge.direct_url(&remote.url).await
    }

    /// The same file at an address that needs no key.
    pub async fn loadable(&self, file: RemoteFile) -> Result<RemoteFile> {
        Ok(RemoteFile { url: self.curseforge.direct_url(&file.url).await?, ..file })
    }

    /// Always from the pack's manifest: the archive its author made for servers lacks the client's mods.
    async fn curseforge_client(&self, project: u32, version: u32) -> Result<ClientPack> {
        let version = self.curse_version(project, version).await?;
        let folder = version.manifest.folder();
        let packed = holds(&version.entries, &folder);
        let (files, missing) = self.curseforge_files(&version.manifest).await?;
        Ok(ClientPack {
            id: String::new(),
            runtime: version.runtime,
            archive: packed.then_some(version.archive),
            overrides: if packed { vec![folder] } else { Vec::new() },
            files,
            missing,
            server_only: HashSet::new(),
        })
    }

    async fn curseforge_files(&self, manifest: &Manifest) -> Result<(Vec<ClientFile>, Vec<MissingFile>)> {
        let ids: Vec<u32> = manifest.files.iter().map(|file| file.file).collect();
        let projects: Vec<u32> = manifest.files.iter().map(|file| file.project).collect();
        let (records, projects) =
            tokio::try_join!(self.curseforge.files_by_id(&ids), self.curseforge.projects(&projects))?;
        let projects: HashMap<u32, Mod> = projects.into_iter().map(|project| (project.id, project)).collect();
        // Files CurseForge may not hand out may be on Modrinth too.
        let closed: Vec<String> = records
            .values()
            .filter(|file| remote(file).is_none())
            .filter_map(|file| file.sha1().map(str::to_owned))
            .collect();
        let twins = if closed.is_empty() { HashMap::new() } else { self.twins(&closed).await.found };

        let (mut files, mut missing) = (Vec::new(), Vec::new());
        for entry in &manifest.files {
            let project = projects.get(&entry.project);
            let optional = !entry.required;
            let Some(folder) = folder(project) else { continue };
            let Some(record) = records.get(&entry.file) else {
                let about = blocked(project, format!("{} (deleted)", entry.project));
                missing.push(MissingFile { sha1: None, about });
                continue;
            };
            let path = format!("{folder}/{}", record.file_name);
            let origin = Origin::Curseforge { project: record.mod_id, file: record.id };
            if let Some(file) = remote(record) {
                files.push(ClientFile { path, file, origin, optional });
            } else if let Some(file) = record.sha1().and_then(|sha1| twins.get(sha1)) {
                files.push(ClientFile { path, file: file.clone(), origin: Origin::Address, optional });
            } else {
                let about = blocked(project, record.file_name.clone());
                missing.push(MissingFile { sha1: record.sha1().map(str::to_owned), about });
            }
        }
        Ok((files, missing))
    }
}

/// A pack in Modrinth's format, whose index names the client's files.
fn listed(plan: Plan) -> ClientPack {
    let files = plan.files.into_iter().map(|file| ClientFile {
        path: file.path,
        file: file.file,
        origin: Origin::Address,
        optional: file.optional,
    });
    ClientPack {
        id: String::new(),
        runtime: plan.runtime,
        archive: plan.archive,
        overrides: plan.overrides,
        files: files.collect(),
        missing: Vec::new(),
        server_only: plan.left_out.into_iter().collect(),
    }
}

/// Where files of the project go in the game's folder; one whose kind is not known is taken for a mod.
fn folder(project: Option<&Mod>) -> Option<&'static str> {
    let Some(class) = project.and_then(|project| project.class_id) else { return Class::Mods.folder() };
    [Class::Mods, Class::ResourcePacks, Class::Shaders].into_iter().find(|known| known.id() == class)?.folder()
}
