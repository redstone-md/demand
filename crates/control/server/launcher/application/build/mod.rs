//! Gathers what a player's game needs for a server: its pack, the loader, and the mods on its disk. Runs in the
//! background, since a pack's files may have to be read once to learn their SHA-256.

mod base;
mod choices;
mod digests;
mod extras;

use std::sync::Arc;

use voltrs::{Error, Result, StatusCode, log};

use super::LauncherService;
use crate::app::now;
use crate::launcher::domain::{Content, LauncherServer};
use crate::machines::Machines;
use crate::packs::Packs;
use crate::packs::application::Disk;
use crate::packs::domain::{Loader, PackSource};
use crate::plugins::Plugins;
use crate::plugins::application::configured_version;
use crate::plugins::domain::Software;
use crate::servers::Servers;
use crate::servers::domain::Server;
use base::{Recipe, no_engine};
use extras::{Mods, target};

/// How long a build that failed waits before it is tried again by itself, in seconds.
const RETRY: i64 = 15 * 60;
/// The mods on the server's disk are not known yet.
const UNSEEN: &str = "unseen";
/// Starts the fingerprint of every list; a new one has them all made again.
const FORMAT: &str = "2 ";
/// Starts it instead while nobody could be asked about the mods; such a list is made again after a while.
const UNDESCRIBED: &str = "? ";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BuildPhase {
    /// Looking up the pack and the server's mods.
    Gathering,
    /// Reading files nobody gave a SHA-256 for.
    Reading {
        done: u32,
        total: u32,
    },
    Done,
    /// Nothing is known until the server's machine answers.
    Waiting,
    Failed(String),
}

#[derive(Clone, Debug)]
pub struct BuildState {
    pub phase: BuildPhase,
    /// Unix seconds.
    pub at: i64,
}

impl BuildState {
    pub fn runs(&self) -> bool {
        matches!(self.phase, BuildPhase::Gathering | BuildPhase::Reading { .. })
    }
}

impl LauncherService {
    pub fn build_state(&self, server_id: &str) -> Option<BuildState> {
        self.builds().get(server_id).cloned()
    }

    fn phase(&self, server_id: &str, phase: BuildPhase) {
        self.builds().insert(server_id.to_owned(), BuildState { phase, at: now() });
    }

    /// Looks at every listed server and gathers again what changed.
    pub async fn refresh(self: &Arc<Self>) -> Result<()> {
        for server in self.servers.enabled().await? {
            let failed = |state: &BuildState| matches!(state.phase, BuildPhase::Failed(_)) && now() - state.at < RETRY;
            if !self.build_state(&server.server_id).as_ref().is_some_and(failed) {
                self.build(&server.server_id, false)?;
            }
        }
        self.store.tidy().await;
        Ok(())
    }

    /// Gathers the server's files in the background unless that goes on already; when nothing changed since the
    /// last time, only with `anew`.
    pub fn build(self: &Arc<Self>, server_id: &str, anew: bool) -> Result<()> {
        {
            let mut builds = self.builds();
            if builds.get(server_id).is_some_and(BuildState::runs) {
                return Ok(());
            }
            builds.insert(server_id.to_owned(), BuildState { phase: BuildPhase::Gathering, at: now() });
        }
        let (service, server_id) = (self.clone(), server_id.to_owned());
        self.app()?.spawn(async move {
            let app = service.app.get().expect("the service was attached before it could spawn");
            let phase = tokio::select! {
                // The next start of Demand gathers again.
                () = app.stopping() => return,
                built = service.gather(&server_id, anew) => match built {
                    Ok(phase) => phase,
                    Err(error) => {
                        log::warn(&format!("server {server_id}: its launcher files: {error}"));
                        BuildPhase::Failed(error.message().to_owned())
                    }
                },
            };
            service.phase(&server_id, phase);
        });
        Ok(())
    }

    async fn gather(&self, server_id: &str, anew: bool) -> Result<BuildPhase> {
        let _slot = self.slots.acquire().await.map_err(|error| Error::internal(error.to_string()))?;
        let app = self.app()?;
        let Some(server) = app.state::<Servers>().service.find(server_id).await? else {
            self.forget(server_id).await?;
            return Ok(BuildPhase::Done);
        };
        let before = self.store.content(server_id).await;
        let machines = app.state::<Machines>().service.clone();
        let disk = Disk::new(machines.clone(), server.machine_id.as_deref(), server_id);
        let Some(recipe) = self.recipe(&server, disk.as_ref()).await? else {
            return match (disk, before) {
                (None, Some(_)) => Ok(BuildPhase::Done),
                (None, None) => Ok(BuildPhase::Waiting),
                (Some(_), _) => Err(no_engine()),
            };
        };
        let id = recipe.id();
        let engine = self.engine_of(&recipe);
        let modded = engine.is_some();
        let mods = match (disk, server.machine_id.as_deref(), engine) {
            (Some(disk), Some(machine_id), Some((loader, game))) => {
                let target = target(server_id, machine_id, loader, &game);
                let jars = app.state::<Plugins>().service.jars(&target, &machines).await?;
                Some(Mods { disk, target, jars })
            }
            _ => None,
        };
        let known = before.as_ref().and_then(|content| content.fingerprint.split_once('\n'));
        let seen = match (&mods, known) {
            (Some(mods), _) => mods.fingerprint(),
            // The mods stay as they were seen last.
            (None, Some((_, seen))) => seen.to_owned(),
            (None, None) => UNSEEN.to_owned(),
        };
        let fingerprint = format!("{FORMAT}{id}\n{seen}");
        let undescribed = format!("{UNDESCRIBED}{id}\n{seen}");
        let dated = before.as_ref().is_some_and(|content| !content.fingerprint.starts_with(FORMAT));
        if dated && modded && mods.is_none() && seen != UNSEEN {
            // Nothing is known about the mods added to it before the server's machine answers.
            return Ok(BuildPhase::Done);
        }
        let current = |content: &Arc<Content>| {
            content.fingerprint == fingerprint
                || (content.fingerprint == undescribed && now() - content.built_at < RETRY)
        };
        if !anew && before.as_ref().is_some_and(current) {
            return Ok(BuildPhase::Done);
        }
        let base = self.base(server_id, recipe).await?;
        let engine = base.engine.clone();
        let (files, missing) = match &mods {
            Some(mods) => self.with_mods(server_id, base, mods).await?,
            None => {
                let missing = base.missing.iter().cloned().map(Into::into).collect();
                (self.without_mods(base, before.clone()), missing)
            }
        };
        let (files, described) = self.describe(files, before.as_deref()).await?;
        let fingerprint = if described { fingerprint } else { undescribed };
        self.settle(server_id, Content::new(fingerprint, engine, files, missing)).await?;
        Ok(BuildPhase::Done)
    }

    /// Where the server's files come from; `None` when neither its settings nor its disk tell.
    async fn recipe(&self, server: &Server, disk: Option<&Disk>) -> Result<Option<Recipe>> {
        if let Some(pack) = self.app()?.state::<Packs>().service().of_server(&server.id).await? {
            let ids = (pack.project.parse(), pack.version.parse());
            return Ok(Some(match (pack.source, ids) {
                (PackSource::Ftb, (Ok(project), Ok(version))) => Recipe::Ftb(project, version),
                _ => Recipe::Pack(Box::new(pack)),
            }));
        }
        let Some(disk) = disk else { return Ok(None) };
        if let Some((pack, version)) = disk.ftb().await? {
            return Ok(Some(Recipe::Ftb(pack, version)));
        }
        let loader = Software::detect(&server.egg_name).map(|software| match software {
            Software::Fabric => Some(Loader::Fabric),
            Software::Quilt => Some(Loader::Quilt),
            Software::Forge => Some(Loader::Forge),
            Software::NeoForge => Some(Loader::Neoforge),
            _ => None,
        });
        Ok(disk.engine(loader, configured_version(server)).await.map(Recipe::Plain))
    }

    /// The loader and game version of a server with mods.
    fn engine_of(&self, recipe: &Recipe) -> Option<(Loader, String)> {
        match recipe {
            Recipe::Pack(pack) => Some((pack.runtime.loader, pack.runtime.game_version.clone())),
            Recipe::Plain(engine) => Some((engine.loader?, engine.game_version.clone())),
            // Only used to look for updates, which the launcher does not.
            Recipe::Ftb(..) => Some((Loader::Neoforge, String::new())),
        }
    }

    pub async fn listed_server(&self, server_id: &str) -> Result<Option<LauncherServer>> {
        Ok(self.listed().await?.into_iter().find(|server| server.server_id == server_id))
    }
}

/// Something the owner can act on.
fn failed(text: impl Into<String>) -> Error {
    Error::new(StatusCode::UNPROCESSABLE_ENTITY, text.into()).public()
}

fn broken(text: String) -> Error {
    failed(text)
}
