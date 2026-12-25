//! What other modules ask of CurseForge: search, projects, files, texts and categories, each with the
//! instance's key.

mod key;
#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::sync::Arc;

use serde_json::json;
use voltrs::{Error, Result, StatusCode};

use crate::auth::domain::SettingRepository;
use crate::clouds::application::Sealer;
use crate::curseforge::domain::{
    Category, Class, File, GAME_ID, GameVersion, MAX_PAGE_SIZE, MAX_RESULTS, Mod, ModLoader, Search,
};
use crate::curseforge::infrastructure::{Api, ApiError};

/// Ids one bulk request carries.
const CHUNK: usize = 500;
const UNREACHABLE: &str = "CurseForge cannot be reached right now; try again in a minute.";
const REFUSED: &str = "CurseForge does not accept this instance's API key; an admin has to replace it.";
pub const NO_KEY: &str = "CurseForge needs an API key; an admin has to add it in the panel's settings.";

/// Host of `File::download_url`; it asks for the key and redirects to the file.
const DOWNLOAD_HOST: &str = "https://edge.forgecdn.net/";

pub struct CurseForgeService {
    api: Api,
    settings: Arc<dyn SettingRepository>,
    /// `None` when the master key cannot be loaded; a key then comes only from the environment.
    sealer: Option<Sealer>,
    environment: Option<String>,
    built_in: Option<&'static str>,
}

/// One page of files or projects.
pub struct Found<T> {
    pub items: Vec<T>,
    pub total: u32,
}

impl CurseForgeService {
    pub fn new(
        api: Api,
        settings: Arc<dyn SettingRepository>,
        sealer: Option<Sealer>,
        environment: Option<String>,
        built_in: Option<&'static str>,
    ) -> Self {
        let built_in = built_in.map(str::trim).filter(|key| !key.is_empty());
        Self { api, settings, sealer, environment: environment.map(|key| key.trim().to_owned()), built_in }
    }

    pub async fn search(&self, search: &Search) -> Result<Found<Mod>> {
        let limit = search.limit.clamp(1, MAX_PAGE_SIZE);
        if search.offset + limit > MAX_RESULTS {
            return Ok(Found { items: Vec::new(), total: MAX_RESULTS });
        }
        let (field, order) = search.sort.field();
        let mut query = vec![
            ("gameId", GAME_ID.to_string()),
            ("classId", search.class.id().to_string()),
            ("sortField", field.to_string()),
            ("sortOrder", order.to_owned()),
            ("index", search.offset.to_string()),
            ("pageSize", limit.to_string()),
        ];
        let text = search.query.trim();
        query.extend((!text.is_empty()).then(|| ("searchFilter", text.to_owned())));
        query.extend(search.category.map(|id| ("categoryId", id.to_string())));
        query.extend(search.game_version.clone().map(|version| ("gameVersion", version)));
        query.extend(search.loader.map(|loader| ("modLoaderType", loader.id().to_string())));
        let answer = self.api.get(&self.key().await?, "/v1/mods/search", &query).await.map_err(failure)?;
        Ok(Found { items: answer.data, total: answer.pagination.total_count.min(MAX_RESULTS) })
    }

    pub async fn project(&self, id: u32) -> Result<Mod> {
        Ok(self.api.get(&self.key().await?, &format!("/v1/mods/{id}"), &[]).await.map_err(failure)?.data)
    }

    /// Projects by id; those that are gone are left out.
    pub async fn projects(&self, ids: &[u32]) -> Result<Vec<Mod>> {
        let mut projects = Vec::with_capacity(ids.len());
        let key = self.key().await?;
        for chunk in ids.chunks(CHUNK) {
            let found: Vec<Mod> =
                self.api.post(&key, "/v1/mods", &json!({ "modIds": chunk })).await.map_err(failure)?;
            projects.extend(found);
        }
        Ok(projects)
    }

    /// The project's page as its author wrote it: HTML that must be cleaned before it is shown.
    pub async fn description(&self, id: u32) -> Result<String> {
        let path = format!("/v1/mods/{id}/description");
        Ok(self.api.get(&self.key().await?, &path, &[]).await.map_err(failure)?.data)
    }

    /// One page of a project's files, newest first.
    pub async fn files(
        &self,
        id: u32,
        game_version: Option<&str>,
        loader: Option<ModLoader>,
        offset: u32,
        limit: u32,
    ) -> Result<Found<File>> {
        let limit = limit.clamp(1, MAX_PAGE_SIZE);
        let mut query = vec![("index", offset.to_string()), ("pageSize", limit.to_string())];
        query.extend(game_version.map(|version| ("gameVersion", version.to_owned())));
        query.extend(loader.map(|loader| ("modLoaderType", loader.id().to_string())));
        let path = format!("/v1/mods/{id}/files");
        let answer = self.api.get(&self.key().await?, &path, &query).await.map_err(failure)?;
        Ok(Found { items: answer.data, total: answer.pagination.total_count })
    }

    pub async fn file(&self, project: u32, file: u32) -> Result<File> {
        let path = format!("/v1/mods/{project}/files/{file}");
        Ok(self.api.get(&self.key().await?, &path, &[]).await.map_err(failure)?.data)
    }

    /// Files by id, whatever project they belong to; those that are gone are left out.
    pub async fn files_by_id(&self, ids: &[u32]) -> Result<HashMap<u32, File>> {
        let mut files = HashMap::with_capacity(ids.len());
        let key = self.key().await?;
        for chunk in ids.chunks(CHUNK) {
            let found: Vec<File> =
                self.api.post(&key, "/v1/mods/files", &json!({ "fileIds": chunk })).await.map_err(failure)?;
            files.extend(found.into_iter().map(|file| (file.id, file)));
        }
        Ok(files)
    }

    /// The file's changelog: HTML that must be cleaned before it is shown.
    pub async fn changelog(&self, project: u32, file: u32) -> Result<String> {
        let path = format!("/v1/mods/{project}/files/{file}/changelog");
        Ok(self.api.get(&self.key().await?, &path, &[]).await.map_err(failure)?.data)
    }

    /// The categories of a class, without the class itself.
    pub async fn categories(&self, class: Class) -> Result<Vec<Category>> {
        let query = [("gameId", GAME_ID.to_string()), ("classId", class.id().to_string())];
        let found: Vec<Category> =
            self.api.get(&self.key().await?, "/v1/categories", &query).await.map_err(failure)?.data;
        Ok(found.into_iter().filter(|category| category.is_class != Some(true)).collect())
    }

    /// Every Minecraft version a search can filter by, newest first; snapshots are left out.
    pub async fn game_versions(&self) -> Result<Vec<String>> {
        let query = [("sortDescending", "true".to_owned())];
        let found: Vec<GameVersion> =
            self.api.get(&self.key().await?, "/v1/minecraft/version", &query).await.map_err(failure)?.data;
        let names = found.into_iter().map(|version| version.version_string);
        Ok(names.filter(|name| name.bytes().all(|b| b.is_ascii_digit() || b == b'.')).collect())
    }

    /// An address an agent can download `url` (a `File::download_url`) from without the instance's key.
    pub async fn direct_url(&self, url: &str) -> Result<String> {
        if !url.starts_with(DOWNLOAD_HOST) {
            return Ok(url.to_owned());
        }
        self.api.follow(&self.key().await?, url).await.map_err(failure)
    }
}

fn failure(error: ApiError) -> Error {
    let answer = |text: &str| Error::new(StatusCode::BAD_GATEWAY, text).public();
    match error {
        ApiError::NotFound => Error::not_found(),
        ApiError::Refused => answer(REFUSED),
        ApiError::Unreachable => answer(UNREACHABLE),
    }
}
