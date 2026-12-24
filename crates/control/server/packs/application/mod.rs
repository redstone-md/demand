//! Use cases of modpacks: the catalogue of both sources, what a version needs, servers made from packs, and
//! the list of files a server's agent installs.

mod client;
mod curse;
mod curse_plan;
mod modrinth;
mod servers;
mod twins;
mod uploads;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use voltrs::{Error, Result, StatusCode};

use crate::curseforge::application::CurseForgeService;
use crate::packs::domain::{
    PackCard, PackDetails, PackPreview, PackQuery, PackRepository, PackSource, PackVersion, Plan, Slice,
    suggested_memory,
};
use crate::packs::infrastructure::{ArchiveReader, Uploads};
use crate::plugins::application::PluginService;

pub use servers::InstallWatch;

/// Cards a source gives per page.
const PAGE: u32 = 20;
/// Versions listed per page.
const VERSIONS: usize = 25;

pub struct PackService {
    packs: Arc<dyn PackRepository>,
    /// Holds the Modrinth client, whose rate limit and cache all of Demand shares.
    plugins: Arc<PluginService>,
    curseforge: Arc<CurseForgeService>,
    archives: ArchiveReader,
    uploads: Uploads,
    /// The version each server was last started with, until it is known whether it got installed.
    started: Mutex<HashMap<String, String>>,
}

/// One page of the catalogue, and what went wrong at one source while the other answered.
pub struct Results {
    pub cards: Vec<PackCard>,
    pub more: bool,
    pub problems: Vec<String>,
}

impl PackService {
    pub fn new(
        packs: Arc<dyn PackRepository>,
        plugins: Arc<PluginService>,
        curseforge: Arc<CurseForgeService>,
        archives: ArchiveReader,
        uploads: Uploads,
    ) -> Self {
        Self { packs, plugins, curseforge, archives, uploads, started: Mutex::default() }
    }

    /// Searches one source, or both when `source` is `None`: then their results alternate, the more downloaded
    /// first, and a source that does not answer only leaves a note.
    pub async fn search(&self, source: Option<PackSource>, query: &PackQuery) -> Result<Results> {
        match source {
            Some(PackSource::Modrinth) => self.search_modrinth(query).await.map(Results::from),
            Some(PackSource::Curseforge) => self.search_curseforge(query).await.map(Results::from),
            Some(PackSource::File) => Ok(empty().into()),
            None if !self.curseforge.ready().await? => self.search_modrinth(query).await.map(Results::from),
            None => {
                let has =
                    |known: fn(&crate::packs::domain::Category) -> bool| query.category.as_ref().is_none_or(known);
                let (first, second) = tokio::join!(
                    async {
                        if has(|category| category.modrinth.is_some()) {
                            self.search_modrinth(query).await
                        } else {
                            Ok(empty())
                        }
                    },
                    async {
                        if has(|category| category.curseforge.is_some()) {
                            self.search_curseforge(query).await
                        } else {
                            Ok(empty())
                        }
                    },
                );
                merged(first, second)
            }
        }
    }

    pub async fn details(&self, source: PackSource, id: &str) -> Result<PackDetails> {
        match source {
            PackSource::Modrinth => self.modrinth_details(id).await,
            PackSource::Curseforge => self.curseforge_details(curse::number(id)?).await,
            PackSource::File => self.file_details(id).await,
        }
    }

    /// The pack without its description, for the server that runs it.
    pub async fn card(&self, source: PackSource, id: &str) -> Result<PackCard> {
        match source {
            PackSource::Modrinth => self.modrinth_details(id).await.map(|details| details.card),
            PackSource::Curseforge => self.curseforge_card(curse::number(id)?).await,
            PackSource::File => self.file_details(id).await.map(|details| details.card),
        }
    }

    /// The versions of a pack, newest first.
    pub async fn versions(&self, source: PackSource, id: &str, page: usize) -> Result<Slice<PackVersion>> {
        match source {
            PackSource::Modrinth => self.modrinth_versions(id, page).await,
            PackSource::Curseforge => self.curseforge_versions(curse::number(id)?, page).await,
            PackSource::File => self.file_version(id).await.map(|version| Slice { items: vec![version], more: false }),
        }
    }

    /// What changed in a version, as cleaned HTML.
    pub async fn changelog(&self, source: PackSource, id: &str, version: &str) -> Result<String> {
        match source {
            PackSource::Modrinth => self.modrinth_changelog(id, version).await,
            PackSource::Curseforge => self.curseforge_changelog(curse::number(id)?, curse::number(version)?).await,
            PackSource::File => Ok(String::new()),
        }
    }

    /// What a server of this version gets, before one is made.
    pub async fn preview(&self, source: PackSource, id: &str, version: &str) -> Result<PackPreview> {
        let plan = self.plan(source, id, version).await?;
        Ok(PackPreview {
            version: version.to_owned(),
            loader: plan.runtime.loader,
            java: plan.runtime.java(),
            mods: u32::try_from(plan.mods).unwrap_or(u32::MAX),
            size: plan.size(),
            memory_mb: suggested_memory(plan.mods),
            server_pack: plan.server_pack,
            loader_version: plan.runtime.loader_version,
            game_version: plan.runtime.game_version,
            left_out: plan.left_out,
            blocked: plan.blocked,
        })
    }

    async fn plan(&self, source: PackSource, id: &str, version: &str) -> Result<Plan> {
        match source {
            PackSource::Modrinth => self.modrinth_plan(id, version).await,
            PackSource::Curseforge => self.curseforge_plan(curse::number(id)?, curse::number(version)?).await,
            PackSource::File => self.file_plan(version).await,
        }
    }
}

fn empty() -> Slice<PackCard> {
    Slice { items: Vec::new(), more: false }
}

impl From<Slice<PackCard>> for Results {
    fn from(slice: Slice<PackCard>) -> Self {
        Self { cards: slice.items, more: slice.more, problems: Vec::new() }
    }
}

fn merged(first: Result<Slice<PackCard>>, second: Result<Slice<PackCard>>) -> Result<Results> {
    let mut problems = Vec::new();
    let mut lists = Vec::new();
    for answer in [first, second] {
        match answer {
            Ok(slice) => lists.push(slice),
            Err(error) if problems.is_empty() || !lists.is_empty() => problems.push(error.message().to_owned()),
            Err(error) => return Err(error),
        }
    }
    let more = lists.iter().any(|slice| slice.more);
    let mut lists: Vec<_> = lists.into_iter().map(|slice| slice.items.into_iter()).collect();
    lists.sort_by_key(|items| std::cmp::Reverse(items.as_slice().first().map_or(0, |card| card.downloads)));
    let mut cards = Vec::new();
    loop {
        let before = cards.len();
        cards.extend(lists.iter_mut().filter_map(Iterator::next));
        if cards.len() == before {
            return Ok(Results { cards, more, problems });
        }
    }
}

/// A pack that cannot be used, with the reason for the person who chose it.
fn refused(reason: impl Into<String>) -> Error {
    Error::new(StatusCode::UNPROCESSABLE_ENTITY, reason.into()).public()
}
