//! What is known about the mods, and which of them the owner leaves to the players.

use std::collections::{HashMap, HashSet};

use futures_util::{StreamExt, stream};
use tokio::task::spawn_blocking;
use voltrs::{Error, Result, log};

use super::super::LauncherService;
use crate::launcher::domain::{About, Content, ContentFile, icon};
use crate::plugins::Plugins;
use crate::plugins::domain::{Project, Version};

/// Icons loaded at once.
const AT_ONCE: usize = 8;
const REQUIRED: &str = "required";

/// Versions by the SHA-1 of their files, and their projects by id.
type Catalogued = (HashMap<String, Version>, HashMap<String, Project>);

impl LauncherService {
    async fn catalogued(&self, digests: &[String]) -> Result<Catalogued> {
        let catalog = self.app()?.state::<Plugins>().service.catalog();
        let versions = catalog.by_hashes(digests).await?;
        let ids: HashSet<String> = versions.values().map(|version| version.project_id.clone()).collect();
        let mut ids: Vec<String> = ids.into_iter().collect();
        ids.sort();
        let projects = catalog.projects(&ids).await?.into_iter();
        Ok((versions, projects.map(|project| (project.id.clone(), project)).collect()))
    }

    /// Adds what Modrinth knows about the mods. A file without its SHA-1 keeps what is known about it. While
    /// Modrinth does not answer, `false` comes with what `before` told, since players need the files either way.
    pub(super) async fn describe(
        &self,
        mut files: Vec<(ContentFile, Option<String>)>,
        before: Option<&Content>,
    ) -> Result<(Vec<ContentFile>, bool)> {
        let is_mod = |file: &ContentFile| file.path.starts_with("mods/") && file.path.ends_with(".jar");
        let digests: Vec<String> =
            files.iter().filter(|(file, _)| is_mod(file)).filter_map(|(_, sha1)| sha1.clone()).collect();
        let ((versions, projects), described) = match self.catalogued(&digests).await {
            Ok(found) => (found, true),
            Err(error) => {
                log::warn(&format!("the launcher's mods stay without descriptions for now: {error}"));
                let files = files.iter_mut().filter(|(file, _)| is_mod(file) && file.about.is_none());
                for (file, sha1) in files {
                    let same = before.and_then(|before| before.file(&file.sha256)?.about.clone());
                    if let Some(about) = same {
                        file.about = Some(Box::new(About { optional: file.optional, ..*about }));
                        *sha1 = None;
                    }
                }
                (Catalogued::default(), false)
            }
        };
        let known = files.iter().filter_map(|(file, _)| file.about.as_ref());
        let mut taken: HashSet<String> = known.map(|about| about.key.clone()).collect();
        let files = files.into_iter().map(|(mut file, sha1)| {
            if !is_mod(&file) || (sha1.is_none() && file.about.is_some()) {
                return file;
            }
            let version = sha1.and_then(|sha1| versions.get(&sha1));
            let known = version.and_then(|version| Some((version, projects.get(&version.project_id)?)));
            let about = match known {
                Some((version, project)) => About {
                    key: project.id.clone(),
                    name: project.title.clone(),
                    description: project.description.clone(),
                    picture: project.icon_url.clone().filter(|url| !url.is_empty()),
                    icon: None,
                    needs: version.required().filter_map(|needed| needed.project_id.clone()).collect(),
                    both: project.client_side == REQUIRED && project.server_side == REQUIRED,
                    optional: file.optional,
                },
                None => About { optional: file.optional, ..About::of_file(&file.path, &mut taken) },
            };
            file.about = Some(Box::new(about));
            file
        });
        Ok((files.collect(), described))
    }

    /// Makes `content` what players get.
    pub(super) async fn settle(&self, server_id: &str, content: Content) -> Result<()> {
        let _one = self.settling.lock().await;
        self.arrange(server_id, content).await
    }

    /// Notes which mods players may do without, by key, and gives them the new list at once.
    pub async fn pick_mods(&self, server_id: &str, choices: &[(String, bool)]) -> Result<()> {
        let content = self.content(server_id).await.ok_or_else(Error::not_found)?;
        let free: HashSet<&str> = content
            .files
            .iter()
            .filter_map(|file| file.about.as_ref().filter(|about| !about.fixed()).map(|about| about.key.as_str()))
            .collect();
        if let Some((key, _)) = choices.iter().find(|(key, _)| !free.contains(key.as_str())) {
            return Err(Error::bad_request(format!("{key} is not a mod players can do without.")));
        }
        self.servers.choose(server_id, choices).await?;
        let _one = self.settling.lock().await;
        // Read again: a build may have ended meanwhile.
        match self.content(server_id).await {
            Some(content) => self.arrange(server_id, (*content).clone()).await,
            None => Ok(()),
        }
    }

    /// Applies the owner's choices and keeps the list. One at a time, or an older choice could win.
    async fn arrange(&self, server_id: &str, mut content: Content) -> Result<()> {
        content.choose(&self.servers.choices(server_id).await?);
        let before = self.content(server_id).await;
        let mut icons: HashMap<String, String> = before
            .iter()
            .flat_map(|before| before.icons())
            .map(|(picture, icon)| (picture.to_owned(), icon.to_owned()))
            .collect();
        let shown = content.files.iter().filter(|file| file.optional).filter_map(|file| file.about.as_ref());
        let new: HashSet<String> =
            shown.filter_map(|about| about.picture.clone()).filter(|picture| !icons.contains_key(picture)).collect();
        let loaded: Vec<_> =
            stream::iter(new.into_iter().map(|picture| self.icon(picture))).buffer_unordered(AT_ONCE).collect().await;
        icons.extend(loaded.into_iter().flatten());
        content.illustrate(&icons);
        self.store.save(server_id, content).await
    }

    /// Keeps the icon at an address; a mod can do without one.
    async fn icon(&self, picture: String) -> Option<(String, String)> {
        let content = self.web.picture(&picture).await?;
        let store = self.store.clone();
        let kept = spawn_blocking(move || store.keep(&icon(&content)?).ok()).await.ok()??;
        Some((picture, kept.sha256))
    }
}
