//! The map catalogue: CurseForge's "Worlds". Answers go straight to the page and are kept nowhere, as its terms ask.

use std::collections::HashSet;

use voltrs::prelude::*;

use super::actions::{SavesOf, files_of, service, switcher};
use crate::app::markup::clean_html;
use crate::auth::domain::Role;
use crate::auth::presentation::guards::{current_user, signed_in};
use crate::curseforge::CurseForge;
use crate::curseforge::application::Found;
use crate::curseforge::domain::{Class, File as MapFileRecord, Mod, Search, Sort};
use crate::machines::domain::ConsoleEvent;
use crate::saves::application::{SaveJob, downloadable, map};
use crate::saves::domain::MapFit;
use crate::servers::presentation::access::audit;

const PAGE: u32 = 24;
/// Files a map's dialog offers: the newest, and the newest for the server's version, which may be further back.
const FILES: u32 = 30;
const FILES_FOR_VERSION: u32 = 10;
const SCREENSHOTS: usize = 12;

/// What the catalogue can be asked for.
#[model]
pub struct MapCatalog {
    /// Whether this instance has a CurseForge key; without one the catalogue is empty.
    pub connected: bool,
    /// Whether the viewer can add the key.
    pub admin: bool,
    /// The Minecraft version the server runs, when it is known.
    pub game_version: Option<String>,
    pub game_versions: Vec<String>,
    pub categories: Vec<MapCategory>,
}

#[model]
pub struct MapCategory {
    pub id: u32,
    pub name: String,
}

/// An order of the catalogue.
#[model]
#[derive(Clone, Copy, Debug, Default)]
#[serde(rename_all = "lowercase")]
pub enum MapSort {
    #[default]
    Popularity,
    Downloads,
    Updated,
    Newest,
    Name,
}

impl From<MapSort> for Sort {
    fn from(sort: MapSort) -> Self {
        match sort {
            MapSort::Popularity => Self::Popularity,
            MapSort::Downloads => Self::Downloads,
            MapSort::Updated => Self::Updated,
            MapSort::Newest => Self::Newest,
            MapSort::Name => Self::Name,
        }
    }
}

#[model]
pub struct SearchMaps {
    pub id: String,
    #[serde(default)]
    pub query: String,
    /// A category's id from `map_catalog`.
    #[serde(default)]
    pub category: Option<u32>,
    /// Only maps for this Minecraft version; empty for all.
    #[serde(default)]
    pub game_version: Option<String>,
    #[serde(default)]
    pub sort: MapSort,
    #[serde(default)]
    pub offset: u32,
}

#[model]
pub struct MapHit {
    pub project: u32,
    pub name: String,
    pub author: String,
    pub summary: String,
    pub picture: Option<String>,
    pub downloads: u64,
    pub categories: Vec<String>,
    /// Minecraft versions of its newest files.
    pub game_versions: Vec<String>,
    /// Its page on CurseForge.
    pub page: Option<String>,
    /// Whether the author lets other programs download it.
    pub installable: bool,
}

#[model]
pub struct MapHits {
    pub hits: Vec<MapHit>,
    pub total: u32,
}

#[model]
pub struct MapRef {
    pub id: String,
    pub project: u32,
}

#[model]
pub struct MapFile {
    pub file: u32,
    pub name: String,
    pub size: u64,
    /// ISO 8601.
    pub date: String,
    pub game_versions: Vec<String>,
    pub fit: MapFit,
    pub installable: bool,
}

#[model]
pub struct MapDetails {
    pub map: MapHit,
    /// The author's text as clean HTML.
    pub description: String,
    pub screenshots: Vec<MapPicture>,
    /// Newest first.
    pub files: Vec<MapFile>,
    /// The file that suits this server best.
    pub suggested: Option<u32>,
}

#[model]
pub struct MapPicture {
    pub title: String,
    pub thumbnail: String,
    pub url: String,
}

#[model]
pub struct InstallMap {
    pub id: String,
    pub project: u32,
    pub file: u32,
    /// Switch to it once it is unpacked.
    #[serde(default)]
    pub play: bool,
    /// Allows a running server to be stopped, switched and started again.
    #[serde(default)]
    pub restart: bool,
}

/// Categories and versions of the map catalogue, and whether this instance can reach it.
#[action(guard = signed_in)]
async fn map_catalog(ctx: Ctx, input: SavesOf) -> Result<MapCatalog> {
    let server = files_of(&ctx, &input.id).await?;
    service(&ctx).takes_maps(&server).await?;
    let admin = current_user(&ctx)?.role == Role::Admin;
    let curseforge = &ctx.state::<CurseForge>().service;
    if !curseforge.ready().await? {
        return Ok(MapCatalog {
            connected: false,
            admin,
            game_version: None,
            game_versions: Vec::new(),
            categories: Vec::new(),
        });
    }
    let saves = service(&ctx);
    let (categories, game_versions, game_version) =
        tokio::join!(curseforge.categories(Class::Worlds), curseforge.game_versions(), saves.game_version(&server));
    let categories = categories?.into_iter().map(|item| MapCategory { id: item.id, name: item.name }).collect();
    let (game_versions, game_version) = (game_versions?, game_version?);
    Ok(MapCatalog { connected: true, admin, game_version, game_versions, categories })
}

#[action(guard = signed_in)]
async fn search_maps(ctx: Ctx, input: SearchMaps) -> Result<MapHits> {
    let server = files_of(&ctx, &input.id).await?;
    service(&ctx).takes_maps(&server).await?;
    let search = Search {
        class: Class::Worlds,
        query: input.query.chars().take(100).collect(),
        category: input.category,
        game_version: input.game_version.filter(|version| !version.is_empty()),
        loader: None,
        sort: input.sort.into(),
        offset: input.offset,
        limit: PAGE,
    };
    let found = ctx.state::<CurseForge>().service.search(&search).await?;
    Ok(MapHits { hits: found.items.iter().map(hit).collect(), total: found.total })
}

#[action(guard = signed_in)]
async fn map_details(ctx: Ctx, input: MapRef) -> Result<MapDetails> {
    let server = files_of(&ctx, &input.id).await?;
    let saves = service(&ctx);
    saves.takes_maps(&server).await?;
    let curseforge = &ctx.state::<CurseForge>().service;
    let version = saves.game_version(&server).await?;
    let (project, description, files, fitting) = tokio::join!(
        curseforge.project(input.project),
        curseforge.description(input.project),
        curseforge.files(input.project, None, None, 0, FILES),
        async {
            match &version {
                Some(version) => curseforge.files(input.project, Some(version), None, 0, FILES_FOR_VERSION).await,
                None => Ok(Found { items: Vec::new(), total: 0 }),
            }
        },
    );
    let project = map(project?)?;
    let mut records = files?.items;
    let listed: HashSet<u32> = records.iter().map(|record| record.id).collect();
    records.extend(fitting?.items.into_iter().filter(|record| !listed.contains(&record.id)));
    let files: Vec<MapFile> = records.into_iter().map(|record| file(&project, record, version.as_deref())).collect();
    let suggested = files.iter().filter(|file| file.installable).min_by_key(|file| file.fit).map(|file| file.file);
    let pictures = project.screenshots.iter().filter(|image| https(&image.url)).take(SCREENSHOTS);
    let screenshots = pictures
        .map(|image| MapPicture {
            title: image.title.clone(),
            thumbnail: if https(&image.thumbnail_url) { image.thumbnail_url.clone() } else { image.url.clone() },
            url: image.url.clone(),
        })
        .collect();
    Ok(MapDetails { map: hit(&project), description: clean_html(&description?), screenshots, files, suggested })
}

/// Installs a map as a new save, as a background job; `save_job` follows it.
#[action(guard = signed_in)]
async fn install_map(ctx: Ctx, input: InstallMap) -> Result<SaveJob> {
    let server = files_of(&ctx, &input.id).await?;
    let then = if input.play { Some(switcher(&ctx, &input.id, input.restart).await?) } else { None };
    audit(&ctx, &server, ConsoleEvent::Files, &format!("curseforge {}", input.project));
    service(&ctx).install_map(server, input.project, input.file, then).await
}

fn https(url: &str) -> bool {
    url.starts_with("https://")
}

fn hit(project: &Mod) -> MapHit {
    let mut game_versions: Vec<String> = Vec::new();
    for index in &project.latest_files_indexes {
        if !game_versions.contains(&index.game_version) {
            game_versions.push(index.game_version.clone());
        }
    }
    MapHit {
        project: project.id,
        name: project.name.clone(),
        author: project.authors.first().map(|author| author.name.clone()).unwrap_or_default(),
        summary: project.summary.clone(),
        picture: project.logo.as_ref().map(|logo| logo.url.clone()).filter(|url| https(url)),
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        downloads: project.download_count as u64,
        categories: project.categories.iter().map(|category| category.name.clone()).collect(),
        game_versions,
        page: project.page().map(str::to_owned),
        installable: project.distributable(),
    }
}

fn file(project: &Mod, record: MapFileRecord, server: Option<&str>) -> MapFile {
    MapFile {
        file: record.id,
        installable: downloadable(project, &record).is_ok(),
        fit: MapFit::of(record.minecraft_versions(), server),
        name: if record.display_name.is_empty() { record.file_name.clone() } else { record.display_name.clone() },
        size: record.file_length,
        date: record.file_date.clone(),
        game_versions: record.minecraft_versions().map(str::to_owned).collect(),
    }
}
