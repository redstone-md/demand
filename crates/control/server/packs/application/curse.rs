//! CurseForge's half of the catalogue. Nothing it answers is kept.

use voltrs::{Error, Result};

use super::{PAGE, PackService, VERSIONS};
use crate::app::markup::clean_html;
use crate::curseforge::domain::{Class, File, Mod, ModLoader, Search, Sort};
use crate::packs::domain::{
    Loader, PackCard, PackDetails, PackQuery, PackSort, PackSource, PackVersion, Picture, Slice, sort_versions,
};

impl PackService {
    pub(super) async fn search_curseforge(&self, query: &PackQuery) -> Result<Slice<PackCard>> {
        let category = match query.category {
            Some(category) => match category.curseforge {
                Some(id) => Some(id),
                None => return Ok(super::empty()),
            },
            None => None,
        };
        let offset = query.page.saturating_mul(PAGE);
        let search = Search {
            class: Class::Modpacks,
            query: query.text.clone(),
            category,
            game_version: query.game_version.clone(),
            loader: query.loader.map(mod_loader),
            sort: match query.sort {
                PackSort::Popular => Sort::Popularity,
                PackSort::Downloads => Sort::Downloads,
                PackSort::Updated => Sort::Updated,
                PackSort::Newest => Sort::Newest,
            },
            offset,
            limit: PAGE,
        };
        let found = self.curseforge.search(&search).await?;
        let more = offset + PAGE < found.total;
        Ok(Slice { items: found.items.into_iter().map(card).collect(), more })
    }

    pub(super) async fn curseforge_details(&self, id: u32) -> Result<PackDetails> {
        let (project, body) = tokio::try_join!(self.curseforge.project(id), self.curseforge.description(id))?;
        if project.class_id.is_some_and(|class| class != Class::Modpacks.id()) {
            return Err(Error::not_found());
        }
        let pictures = project.screenshots.iter();
        let gallery = pictures.map(|shot| Picture { url: shot.url.clone(), title: shot.title.clone() }).collect();
        Ok(PackDetails { card: card(project), body: clean_html(&body), gallery })
    }

    pub(super) async fn curseforge_card(&self, id: u32) -> Result<PackCard> {
        Ok(card(self.curseforge.project(id).await?))
    }

    pub(super) async fn curseforge_versions(&self, id: u32, page: usize) -> Result<Slice<PackVersion>> {
        let size = u32::try_from(VERSIONS).unwrap_or(u32::MAX);
        let offset = u32::try_from(page).unwrap_or(u32::MAX).saturating_mul(size);
        let found = self.curseforge.files(id, None, None, offset, size).await?;
        let more = offset.saturating_add(size) < found.total;
        let files = found.items.iter().filter(|file| file.is_server_pack != Some(true));
        Ok(Slice { items: files.map(version).collect(), more })
    }

    pub(super) async fn curseforge_changelog(&self, id: u32, file: u32) -> Result<String> {
        Ok(clean_html(&self.curseforge.changelog(id, file).await?))
    }
}

/// CurseForge's ids are numbers.
pub(super) fn number(id: &str) -> Result<u32> {
    id.parse().map_err(|_| Error::not_found())
}

fn mod_loader(loader: Loader) -> ModLoader {
    match loader {
        Loader::Neoforge => ModLoader::NeoForge,
        Loader::Forge => ModLoader::Forge,
        Loader::Fabric => ModLoader::Fabric,
        Loader::Quilt => ModLoader::Quilt,
    }
}

fn card(project: Mod) -> PackCard {
    let mut game_versions = project.latest_files_indexes.iter().map(|file| file.game_version.clone()).collect();
    sort_versions(&mut game_versions);
    let listed = |loader: &Loader| {
        project.latest_files_indexes.iter().any(|file| file.mod_loader == Some(mod_loader(*loader).id()))
    };
    PackCard {
        source: PackSource::Curseforge,
        id: project.id.to_string(),
        url: project.page().unwrap_or_default().to_owned(),
        loaders: Loader::ALL.into_iter().filter(listed).collect(),
        installable: project.distributable(),
        author: project.authors.first().map(|author| author.name.clone()).unwrap_or_default(),
        icon: project.logo.map(|logo| if logo.thumbnail_url.is_empty() { logo.url } else { logo.thumbnail_url }),
        art: project.screenshots.first().map(|shot| shot.url.clone()),
        downloads: project.download_count.max(0.0) as u64,
        updated: project.date_released,
        title: project.name,
        summary: project.summary,
        game_versions,
    }
}

pub(super) fn version(file: &File) -> PackVersion {
    let mut game_versions = file.minecraft_versions().map(str::to_owned).collect();
    sort_versions(&mut game_versions);
    PackVersion {
        id: file.id.to_string(),
        name: name(file),
        game_versions,
        loaders: file.game_versions.iter().filter_map(|tag| Loader::parse(tag)).collect(),
        channel: file.channel().to_owned(),
        published: file.file_date.clone(),
        downloads: file.download_count,
        size: file.file_length,
    }
}

/// The name the author gave a file; many only name the archive.
pub(super) fn name(file: &File) -> String {
    let name = if file.display_name.is_empty() { &file.file_name } else { &file.display_name };
    name.trim_end_matches(".zip").to_owned()
}
