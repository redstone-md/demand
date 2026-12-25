//! What Modrinth knows about files by their digests: where else they are, and which run only in the player's game.

use std::collections::{HashMap, HashSet};

use super::PackService;
use crate::packs::domain::{Plan, PlanFile, RemoteFile, download_allowed};

/// Files found on Modrinth, by SHA-1.
#[derive(Default)]
pub(super) struct Twins {
    pub found: HashMap<String, RemoteFile>,
    /// Those that run only in the player's game.
    pub client: HashSet<String>,
}

impl PackService {
    /// The same files on Modrinth, which also knows which mods run only in the player's game. Only a help: with
    /// Modrinth down, the agent still looks at each mod's own metadata.
    pub(super) async fn twins(&self, hashes: &[String]) -> Twins {
        let mut twins = Twins::default();
        let catalog = self.plugins.catalog();
        let Ok(versions) = catalog.by_hashes(hashes).await else { return twins };
        let ids: HashSet<String> = versions.values().map(|version| version.project_id.clone()).collect();
        let projects = catalog.projects(&ids.into_iter().collect::<Vec<_>>()).await.unwrap_or_default();
        let client: HashSet<&str> = projects
            .iter()
            .filter(|project| project.server_side == "unsupported")
            .map(|project| project.id.as_str())
            .collect();
        for (sha1, version) in &versions {
            if client.contains(version.project_id.as_str()) {
                twins.client.insert(sha1.clone());
            }
            let same = version.files.iter().find(|file| file.hashes.sha1.as_deref() == Some(sha1));
            if let Some(file) = same.filter(|file| download_allowed(&file.url)) {
                let remote = RemoteFile {
                    url: file.url.clone(),
                    sha512: file.hashes.sha512.clone(),
                    sha1: Some(sha1.clone()),
                    size: file.size,
                };
                twins.found.insert(sha1.clone(), remote);
            }
        }
        twins
    }

    /// Leaves out what Modrinth lists as client mods though the pack asks for them on a server, as many do that
    /// do not tell the sides apart.
    pub(super) async fn drop_client_mods(&self, plan: &mut Plan) {
        if plan.sided {
            return;
        }
        let hashes: Vec<String> = plan
            .files
            .iter()
            .filter(|file| file.path.starts_with("mods/"))
            .filter_map(|file| file.file.sha1.clone())
            .collect();
        let client = self.twins(&hashes).await.client;
        let (dropped, kept): (Vec<PlanFile>, _) = std::mem::take(&mut plan.files).into_iter().partition(|file| {
            file.path.starts_with("mods/") && file.file.sha1.as_ref().is_some_and(|sha1| client.contains(sha1))
        });
        plan.files = kept;
        plan.mods -= dropped.len();
        plan.left_out.extend(dropped.into_iter().map(|file| file.path["mods/".len()..].to_owned()));
    }
}
