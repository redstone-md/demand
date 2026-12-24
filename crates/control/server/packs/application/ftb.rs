//! Feed The Beast's part of the catalogue: its hundred packs are searched here, since its API has no filters.

use std::cmp::Reverse;

use voltrs::{Error, Result};

use super::{PAGE, PackService, VERSIONS, iso, refused};
use crate::app::markup::clean_markdown;
use crate::packs::domain::{
    FTB_UNKNOWN, FtbPack, FtbProject, FtbVersion, Loader, PackCard, PackDetails, PackQuery, PackSort, PackSource,
    PackVersion, Picture, Plan, PlanFile, RemoteFile, Slice, sort_versions,
};

const SITE: &str = "https://www.feed-the-beast.com/modpacks";

impl PackService {
    pub(super) async fn search_ftb(&self, query: &PackQuery) -> Result<Slice<PackCard>> {
        let packs = self.ftb.all().await?;
        let text = query.text.to_lowercase();
        let words: Vec<&str> = text.split_whitespace().collect();
        let mut found: Vec<&FtbProject> = packs.iter().filter(|pack| fits(pack, query, &words)).collect();
        found.sort_by_key(|pack| {
            let by = match query.sort {
                PackSort::Popular => pack.plays_14d,
                PackSort::Downloads => pack.installs,
                PackSort::Updated => pack.updated().unsigned_abs(),
                PackSort::Newest => pack.released.unsigned_abs(),
            };
            // A pack named so comes before one that only mentions it.
            let named = query.sort == PackSort::Popular && holds(&pack.name, &words);
            Reverse((named, by))
        });
        let from = (query.page as usize).saturating_mul(PAGE as usize).min(found.len());
        let items: Vec<_> = found[from..].iter().take(PAGE as usize).map(|pack| card(pack)).collect();
        Ok(Slice { more: from + items.len() < found.len(), items })
    }

    pub(super) async fn ftb_details(&self, id: &str) -> Result<PackDetails> {
        let pack = self.ftb.project(number(id)?).await?;
        let shots = pack.art.iter().filter(|art| art.kind == "screenshot");
        let gallery =
            shots.map(|art| Picture { url: art.url.clone(), title: art.title.clone().unwrap_or_default() }).collect();
        Ok(PackDetails { card: card(&pack), body: clean_markdown(&pack.description), gallery })
    }

    pub(super) async fn ftb_versions(&self, id: &str, page: usize) -> Result<Slice<PackVersion>> {
        let pack = self.ftb.project(number(id)?).await?;
        let all = pack.installable();
        let from = page.saturating_mul(VERSIONS).min(all.len());
        let items: Vec<_> = all[from..].iter().take(VERSIONS).filter_map(|listed| version(listed)).collect();
        Ok(Slice { more: from + VERSIONS < all.len(), items })
    }

    pub(super) async fn ftb_changelog(&self, id: &str, version: &str) -> Result<String> {
        Ok(clean_markdown(&self.ftb.changelog(number(id)?, number(version)?).await?))
    }

    pub(super) async fn ftb_names(&self, id: &str, version: &str) -> Result<(String, String)> {
        let (pack, version) = (self.ftb.project(number(id)?).await?, number(version)?);
        let version = pack.versions.iter().find(|listed| listed.id == version).ok_or_else(|| refused(FTB_UNKNOWN))?;
        Ok((pack.name.clone(), version.name.clone()))
    }

    pub(super) async fn ftb_plan(&self, id: &str, version: &str) -> Result<Plan> {
        let pack = self.ftb_files(number(id)?, number(version)?).await?;
        pack.for_server().map_err(refused)?;
        let mut plan = Plan::of(pack.runtime);
        for file in pack.files {
            if file.client_only {
                plan.left_out.extend(file.path.strip_prefix("mods/").map(str::to_owned));
                continue;
            }
            plan.mods += usize::from(file.path.starts_with("mods/") && file.path.ends_with(".jar"));
            // One digest is enough, and the list of a pack with eighteen thousand files has to fit into a message.
            let remote = RemoteFile { url: file.url, sha512: None, sha1: Some(file.sha1), size: file.size };
            plan.files.push(PlanFile { path: file.path, file: remote, optional: false });
        }
        if plan.files.is_empty() {
            return Err(refused("This version has files only for the player's game."));
        }
        self.drop_client_mods(&mut plan).await;
        Ok(plan)
    }

    /// Every file of a version, the player's included.
    pub async fn ftb_files(&self, pack: u64, version: u64) -> Result<FtbPack> {
        self.ftb.pack(pack, version).await
    }
}

fn number(id: &str) -> Result<u64> {
    id.parse().map_err(|_| Error::not_found())
}

fn holds(text: &str, words: &[&str]) -> bool {
    let text = text.to_lowercase();
    words.iter().all(|word| text.contains(word))
}

fn fits(pack: &FtbProject, query: &PackQuery, words: &[&str]) -> bool {
    if query.category.is_some_and(|category| category.ftb.is_none_or(|tag| !pack.tagged(tag))) {
        return false;
    }
    let runs = |version: &FtbVersion| {
        version.runtime().is_some_and(|runtime| {
            query.loader.is_none_or(|loader| loader == runtime.loader)
                && query.game_version.as_ref().is_none_or(|game| *game == runtime.game_version)
        })
    };
    holds(&format!("{} {}", pack.name, pack.synopsis), words) && pack.versions.iter().any(runs)
}

fn card(pack: &FtbProject) -> PackCard {
    let runtimes: Vec<_> = pack.installable().into_iter().filter_map(FtbVersion::runtime).collect();
    let mut game_versions = runtimes.iter().map(|runtime| runtime.game_version.clone()).collect();
    sort_versions(&mut game_versions);
    PackCard {
        source: PackSource::Ftb,
        id: pack.id.to_string(),
        title: pack.name.clone(),
        summary: pack.synopsis.clone(),
        author: pack.authors.first().map(|author| author.name.clone()).unwrap_or_default(),
        icon: pack.picture("square"),
        art: pack.picture("splash").or_else(|| pack.picture("screenshot")),
        downloads: pack.installs,
        updated: iso(pack.updated()),
        loaders: Loader::ALL.into_iter().filter(|own| runtimes.iter().any(|runtime| runtime.loader == *own)).collect(),
        game_versions,
        url: format!("{SITE}/{}-{}", pack.id, pack.slug),
        installable: true,
    }
}

fn version(version: &FtbVersion) -> Option<PackVersion> {
    let runtime = version.runtime()?;
    Some(PackVersion {
        id: version.id.to_string(),
        name: version.name.clone(),
        game_versions: vec![runtime.game_version],
        loaders: vec![runtime.loader],
        channel: version.channel.to_lowercase(),
        published: iso(version.updated),
        downloads: 0,
        size: 0,
    })
}
