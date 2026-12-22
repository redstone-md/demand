//! Maps from CurseForge's "Worlds". Nothing the catalogue answers is kept: an installed map remembers only where it
//! came from.

use std::sync::Arc;

use demand_protocol::v1::RemoteFile;
use voltrs::{Error, Result};

use super::disk::ArchiveSource;
use super::import::{Import, Label};
use super::{SaveJob, SaveService, Switcher};
use crate::curseforge::CurseForge;
use crate::curseforge::domain::{Class, File, Mod};
use crate::games::Games;
use crate::machines::Machines;
use crate::plugins::Plugins;
use crate::plugins::application::configured_version;
use crate::plugins::domain::exact_game_version;
use crate::saves::domain::{GameRule, Origin};
use crate::servers::domain::Server;

pub const SOURCE: &str = "curseforge";
const NOT_JAVA: &str = "Maps are for Minecraft Java servers.";
const NOT_A_MAP: &str = "This is not a map.";
const FORBIDDEN: &str = "Its author allows downloads only on CurseForge itself: download it there and import the ZIP.";
const NOT_A_ZIP: &str = "This map is not packed as a ZIP; download it on CurseForge and import the world.";

impl SaveService {
    /// The Minecraft version the server runs: what it is set to, what Paper recorded, or what its world was last
    /// played on.
    pub async fn game_version(&self, server: &Server) -> Result<Option<String>> {
        if let Some(version) = configured_version(server) {
            return Ok(Some(version));
        }
        let app = self.app()?;
        let machines = &app.state::<Machines>().service;
        let platform = app.state::<Plugins>().service.platform(server, machines).await;
        if let Some(version) = platform.and_then(|platform| platform.game_version) {
            return Ok(Some(version));
        }
        // An offline machine tells nothing, and the catalogue works without it.
        let Ok((shelf, _)) = self.shelf(app, &server.id).await else { return Ok(None) };
        let played = shelf.live_level().await.and_then(|level| level.version);
        Ok(played.and_then(|version| exact_game_version(&version)))
    }

    /// Refuses the catalogue for servers that cannot load its worlds.
    pub async fn takes_maps(&self, server: &Server) -> Result<()> {
        let egg = self.app()?.state::<Games>().catalog.egg(&server.egg_id).await?;
        let java = egg.is_some_and(|egg| GameRule::of(&egg).is_some_and(GameRule::is_java));
        if java { Ok(()) } else { Err(Error::bad_request(NOT_JAVA)) }
    }

    /// Installs a map as a new save, as a background job, and with `then` switches to it at once.
    pub async fn install_map(
        self: Arc<Self>,
        server: Server,
        project: u32,
        file: u32,
        then: Option<Switcher>,
    ) -> Result<SaveJob> {
        self.takes_maps(&server).await?;
        let app = self.app()?.clone();
        let catalog = &app.state::<CurseForge>().service;
        let map = map(catalog.project(project).await?)?;
        let file = catalog.file(project, file).await?;
        let url = catalog.direct_url(downloadable(&map, &file)?).await?;
        let origin = Origin {
            source: SOURCE.into(),
            project: map.id.to_string(),
            file: file.id.to_string(),
            name: map.name.clone(),
        };
        let remote = RemoteFile {
            url,
            sha1: file.sha1().unwrap_or_default().to_owned(),
            size: file.file_length,
            ..RemoteFile::default()
        };
        let label = Label { file: file.file_name.clone(), name: map.name, origin: Some(origin) };
        self.start_import(server, Import { source: ArchiveSource::Remote(remote), label }, then).await
    }
}

/// `project`, when it is a world.
pub fn map(project: Mod) -> Result<Mod> {
    if project.class_id != Some(Class::Worlds.id()) {
        return Err(Error::bad_request(NOT_A_MAP));
    }
    Ok(project)
}

/// The address of a file Demand may fetch, or why it may not.
pub fn downloadable<'a>(map: &Mod, file: &'a File) -> Result<&'a str> {
    if file.mod_id != map.id {
        return Err(Error::not_found());
    }
    let url = file.url().filter(|_| map.distributable()).ok_or_else(|| Error::bad_request(FORBIDDEN))?;
    if !file.file_name.to_lowercase().ends_with(".zip") {
        return Err(Error::bad_request(NOT_A_ZIP));
    }
    Ok(url)
}
