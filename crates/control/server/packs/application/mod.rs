//! Use cases of modpacks: the catalogue of all sources, what a version needs, servers made from packs, and
//! the list of files a server's agent installs.

mod capture;
mod client;
mod curse;
mod curse_plan;
mod disk;
mod ftb;
mod library;
mod modrinth;
mod servers;
mod technic;
mod twins;
mod uploads;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use futures_util::future::join_all;
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;
use voltrs::{Error, Result, StatusCode};

use crate::curseforge::application::CurseForgeService;
use crate::packs::domain::{
    LibraryRepository, PackCard, PackDetails, PackPreview, PackQuery, PackRepository, PackSource, PackVersion, Plan,
    Slice,
};
use crate::packs::infrastructure::{ArchiveReader, Ftb, Technic, Uploads};
use crate::plugins::application::PluginService;

pub use capture::{Capture, CaptureJob, Captures};
pub use disk::Disk;
pub use servers::{InstallWatch, Prepared};

/// Cards a source gives per page.
const PAGE: u32 = 20;
/// Versions listed per page.
const VERSIONS: usize = 25;

pub struct PackService {
    packs: Arc<dyn PackRepository>,
    library: Arc<dyn LibraryRepository>,
    captures: Captures,
    /// Holds the Modrinth client, whose rate limit and cache all of Demand shares.
    plugins: Arc<PluginService>,
    curseforge: Arc<CurseForgeService>,
    ftb: Ftb,
    technic: Technic,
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
        library: Arc<dyn LibraryRepository>,
        plugins: Arc<PluginService>,
        curseforge: Arc<CurseForgeService>,
        archives: ArchiveReader,
        uploads: Uploads,
    ) -> Self {
        Self {
            packs,
            library,
            captures: Captures::default(),
            plugins,
            curseforge,
            ftb: Ftb::new(),
            technic: Technic::new(),
            archives,
            uploads,
            started: Mutex::default(),
        }
    }

    /// Searches one source, or all when `source` is `None`: then their results alternate, the more downloaded
    /// first, and a source that does not answer only leaves a note.
    pub async fn search(&self, source: Option<PackSource>, query: &PackQuery) -> Result<Results> {
        if let Some(source) = source {
            return self.search_in(source, query).await.map(Results::from);
        }
        let curseforge = self.curseforge.ready().await?;
        let asked = |source: &PackSource| {
            let ready = *source != PackSource::Curseforge || curseforge;
            ready && query.category.is_none_or(|category| category.known_at(*source))
        };
        let asked = PackSource::CATALOGUES.into_iter().filter(asked);
        merged(join_all(asked.map(|source| self.search_in(source, query))).await)
    }

    async fn search_in(&self, source: PackSource, query: &PackQuery) -> Result<Slice<PackCard>> {
        match source {
            PackSource::Modrinth => self.search_modrinth(query).await,
            PackSource::Curseforge => self.search_curseforge(query).await,
            PackSource::Ftb => self.search_ftb(query).await,
            PackSource::Technic => self.search_technic(query).await,
            PackSource::File => Ok(empty()),
        }
    }

    pub async fn details(&self, source: PackSource, id: &str) -> Result<PackDetails> {
        match source {
            PackSource::Modrinth => self.modrinth_details(id).await,
            PackSource::Curseforge => self.curseforge_details(curse::number(id)?).await,
            PackSource::Ftb => self.ftb_details(id).await,
            PackSource::Technic => self.technic_details(id).await,
            PackSource::File => self.file_details(id).await,
        }
    }

    /// The pack without its description, for the server that runs it.
    pub async fn card(&self, source: PackSource, id: &str) -> Result<PackCard> {
        match source {
            // Its description is a request of its own.
            PackSource::Curseforge => self.curseforge_card(curse::number(id)?).await,
            _ => self.details(source, id).await.map(|details| details.card),
        }
    }

    /// The versions of a pack, newest first.
    pub async fn versions(&self, source: PackSource, id: &str, page: usize) -> Result<Slice<PackVersion>> {
        match source {
            PackSource::Modrinth => self.modrinth_versions(id, page).await,
            PackSource::Curseforge => self.curseforge_versions(curse::number(id)?, page).await,
            PackSource::Ftb => self.ftb_versions(id, page).await,
            PackSource::Technic => self.technic_version(id).await.map(only),
            PackSource::File => self.file_version(id).await.map(only),
        }
    }

    /// What changed in a version, as cleaned HTML.
    pub async fn changelog(&self, source: PackSource, id: &str, version: &str) -> Result<String> {
        match source {
            PackSource::Modrinth => self.modrinth_changelog(id, version).await,
            PackSource::Curseforge => self.curseforge_changelog(curse::number(id)?, curse::number(version)?).await,
            PackSource::Ftb => self.ftb_changelog(id, version).await,
            PackSource::Technic | PackSource::File => Ok(String::new()),
        }
    }

    /// What a server of this version gets, before one is made.
    pub async fn preview(&self, source: PackSource, id: &str, version: &str) -> Result<PackPreview> {
        let plan = self.plan(source, id, version).await?;
        let known = plan.installer.is_none();
        Ok(PackPreview {
            version: version.to_owned(),
            loader: known.then_some(plan.runtime.loader),
            java: plan.runtime.java(),
            mods: known.then(|| u32::try_from(plan.mods).unwrap_or(u32::MAX)),
            size: known.then(|| plan.size()),
            memory_mb: plan.memory_mb(),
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
            PackSource::Ftb => self.ftb_plan(id, version).await,
            PackSource::Technic => self.technic_plan(id, version).await,
            PackSource::File => self.file_plan(version).await,
        }
    }
}

fn empty() -> Slice<PackCard> {
    Slice { items: Vec::new(), more: false }
}

fn only(version: PackVersion) -> Slice<PackVersion> {
    Slice { items: vec![version], more: false }
}

/// Unix seconds as ISO 8601.
fn iso(at: i64) -> String {
    OffsetDateTime::from_unix_timestamp(at).ok().and_then(|at| at.format(&Rfc3339).ok()).unwrap_or_default()
}

impl From<Slice<PackCard>> for Results {
    fn from(slice: Slice<PackCard>) -> Self {
        Self { cards: slice.items, more: slice.more, problems: Vec::new() }
    }
}

fn merged(answers: Vec<Result<Slice<PackCard>>>) -> Result<Results> {
    let mut problems = Vec::new();
    let mut lists = Vec::new();
    let mut failure = None;
    for answer in answers {
        match answer {
            Ok(slice) => lists.push(slice),
            Err(error) => {
                problems.push(error.message().to_owned());
                failure = Some(error);
            }
        }
    }
    if let Some(error) = failure.filter(|_| lists.is_empty()) {
        return Err(error);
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
