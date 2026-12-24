//! Modrinth's half of the catalogue.

use serde::Deserialize;
use voltrs::{Error, Result};

use super::{PAGE, PackService, VERSIONS, refused};
use crate::app::markup::clean_markdown;
use crate::packs::domain::{
    Loader, PackCard, PackDetails, PackQuery, PackSort, PackSource, PackVersion, Picture, Plan, RemoteFile, Side,
    Slice, read_index, sort_versions,
};
use crate::plugins::domain::{SearchHit, Version};

const INDEX: &str = "modrinth.index.json";
const SITE: &str = "https://modrinth.com/modpack";
/// Modrinth refuses offsets past this.
const MAX_OFFSET: u32 = 10_000;

/// A project's page.
#[derive(Deserialize)]
struct Page {
    id: String,
    slug: Option<String>,
    title: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    body: String,
    icon_url: Option<String>,
    #[serde(default)]
    downloads: u64,
    #[serde(default)]
    updated: String,
    #[serde(default)]
    loaders: Vec<String>,
    #[serde(default)]
    game_versions: Vec<String>,
    #[serde(default)]
    server_side: String,
    #[serde(default)]
    gallery: Vec<GalleryItem>,
}

#[derive(Deserialize)]
struct GalleryItem {
    url: String,
    title: Option<String>,
    #[serde(default)]
    featured: bool,
}

#[derive(Deserialize)]
struct GameVersion {
    version: String,
    version_type: String,
}

impl PackService {
    pub(super) async fn search_modrinth(&self, query: &PackQuery) -> Result<Slice<PackCard>> {
        // Packs that only change the player's game make no server.
        let mut facets = vec![
            vec!["project_type:modpack".to_owned()],
            vec!["server_side:required".into(), "server_side:optional".into(), "server_side:unknown".into()],
            match query.loader {
                Some(loader) => vec![format!("categories:{}", loader.as_str())],
                None => Loader::ALL.iter().map(|loader| format!("categories:{}", loader.as_str())).collect(),
            },
        ];
        if let Some(category) = query.category {
            let Some(name) = category.modrinth else { return Ok(super::empty()) };
            facets.push(vec![format!("categories:{name}")]);
        }
        facets.extend(query.game_version.iter().map(|version| vec![format!("versions:{version}")]));
        let index = match query.sort {
            PackSort::Popular => "relevance",
            PackSort::Downloads => "downloads",
            PackSort::Updated => "updated",
            PackSort::Newest => "newest",
        };
        let offset = query.page.saturating_mul(PAGE).min(MAX_OFFSET);
        let facets = serde_json::to_string(&facets).unwrap_or_default();
        let found =
            self.plugins.catalog().search(&query.text, &facets, index, u64::from(offset), u64::from(PAGE)).await?;
        let more = found.offset + (found.hits.len() as u64) < found.total_hits.min(u64::from(MAX_OFFSET));
        Ok(Slice { items: found.hits.into_iter().map(card).collect(), more })
    }

    /// Released game versions, newest first; empty while Modrinth is down, and the filter is then left out.
    pub async fn game_versions(&self) -> Vec<String> {
        let all: Vec<GameVersion> = self.plugins.catalog().lookup("tag", "game_version", "").await.unwrap_or_default();
        let releases = all.into_iter().filter(|version| version.version_type == "release");
        let mut versions = releases.map(|version| version.version).collect();
        sort_versions(&mut versions);
        versions
    }

    pub(super) async fn modrinth_details(&self, id: &str) -> Result<PackDetails> {
        let page: Page = self.plugins.catalog().lookup("project", id, "").await?;
        let mut game_versions = page.game_versions;
        sort_versions(&mut game_versions);
        let art = page.gallery.iter().find(|item| item.featured).or_else(|| page.gallery.first());
        let card = PackCard {
            source: PackSource::Modrinth,
            url: format!("{SITE}/{}", page.slug.as_deref().unwrap_or(&page.id)),
            id: page.id,
            title: page.title,
            summary: page.description,
            author: String::new(),
            icon: page.icon_url,
            art: art.map(|item| item.url.clone()),
            downloads: page.downloads,
            updated: page.updated,
            loaders: loaders(&page.loaders),
            game_versions,
            installable: page.server_side != "unsupported",
        };
        let gallery = page.gallery.into_iter();
        let gallery = gallery.map(|item| Picture { url: item.url, title: item.title.unwrap_or_default() }).collect();
        Ok(PackDetails { card, body: clean_markdown(&page.body), gallery })
    }

    pub(super) async fn modrinth_versions(&self, id: &str, page: usize) -> Result<Slice<PackVersion>> {
        let all = self.modrinth_list(id).await?;
        let from = page.saturating_mul(VERSIONS).min(all.len());
        let items: Vec<_> = all[from..].iter().take(VERSIONS).map(version).collect();
        Ok(Slice { more: from + items.len() < all.len(), items })
    }

    async fn modrinth_list(&self, id: &str) -> Result<Vec<Version>> {
        self.plugins.catalog().lookup("project", id, "/version").await
    }

    pub(super) async fn modrinth_changelog(&self, id: &str, version: &str) -> Result<String> {
        let found = self.modrinth_list(id).await?.into_iter().find(|listed| listed.id == version);
        Ok(clean_markdown(&found.ok_or_else(Error::not_found)?.changelog.unwrap_or_default()))
    }

    pub(super) async fn modrinth_plan(&self, id: &str, version: &str) -> Result<Plan> {
        let mut plan = self.modrinth_files(id, version, Side::Server).await?;
        self.drop_client_mods(&mut plan).await;
        Ok(plan)
    }

    /// What the version's index lists for one side of the game.
    pub(super) async fn modrinth_files(&self, id: &str, version: &str, side: Side) -> Result<Plan> {
        let version = self.plugins.catalog().version(version).await?;
        if version.project_id != id {
            return Err(Error::not_found());
        }
        let file = version.primary_file().filter(|file| file.filename.ends_with(".mrpack"));
        let file = file.ok_or_else(|| refused("This version has no file Demand can install."))?;
        let archive = RemoteFile {
            url: file.url.clone(),
            sha512: file.hashes.sha512.clone(),
            sha1: file.hashes.sha1.clone(),
            size: file.size,
        };
        let listing = self.archives.read(&archive.url, INDEX).await.map_err(refused)?;
        let index = listing.text.ok_or_else(|| refused("This version has no file Demand can install."))?;
        read_index(&index, archive, &listing.entries, side).map_err(refused)
    }
}

fn card(hit: SearchHit) -> PackCard {
    let mut game_versions = hit.versions;
    sort_versions(&mut game_versions);
    PackCard {
        source: PackSource::Modrinth,
        url: format!("{SITE}/{}", hit.slug.as_deref().unwrap_or(&hit.project_id)),
        id: hit.project_id,
        title: hit.title,
        summary: hit.description,
        author: hit.author,
        icon: hit.icon_url.filter(|url| !url.is_empty()),
        art: hit.featured_gallery.or_else(|| hit.gallery.into_iter().next()),
        downloads: hit.downloads,
        updated: hit.date_modified.unwrap_or_default(),
        loaders: loaders(&hit.categories),
        game_versions,
        installable: true,
    }
}

fn loaders(names: &[String]) -> Vec<Loader> {
    names.iter().filter_map(|name| Loader::parse(name)).collect()
}

fn version(version: &Version) -> PackVersion {
    PackVersion {
        id: version.id.clone(),
        name: version.version_number.clone(),
        game_versions: version.game_versions.clone(),
        loaders: loaders(&version.loaders),
        channel: version.version_type.clone(),
        published: version.date_published.clone(),
        downloads: version.downloads,
        size: version.primary_file().map_or(0, |file| file.size),
    }
}
