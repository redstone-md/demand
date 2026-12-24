//! Packs made from an uploaded `.mrpack`: read from this instance's disk, and handed to agents by the gateway.

use std::path::PathBuf;

use demand_protocol::GATEWAY_FILE;
use voltrs::{Result, log};

use super::{PackService, refused};
use crate::app::now;
use crate::machines::application::SharedFiles;
use crate::packs::domain::{
    About, INDEX, PackCard, PackDetails, PackSource, PackVersion, Plan, RemoteFile, SavedPack, Side, read_about,
    read_index,
};
use crate::packs::infrastructure::{Listing, read_local};

const GONE: &str = "This instance does not have the pack's file any more. Upload it again.";
const NO_INDEX: &str = "This is not an .mrpack file: it has no modrinth.index.json.";
/// Characters of an author's summary that are stored.
const MAX_SUMMARY: usize = 300;
const CURSE: &str = "This is a CurseForge pack. Find it in the catalogue instead.";

impl PackService {
    pub async fn append_upload(&self, user_id: &str, upload: &str, offset: u64, content: &[u8]) -> Result<()> {
        self.uploads.append(user_id, upload, offset, content).await
    }

    pub async fn discard_upload(&self, user_id: &str, upload: &str) -> Result<()> {
        self.uploads.discard(user_id, upload).await
    }

    /// Adds a finished upload that is a pack to the account's own packs; returns its id.
    pub async fn finish_upload(&self, user_id: &str, upload: &str) -> Result<String> {
        let part = self.uploads.part(user_id, upload)?;
        self.admit(user_id, part, None).await
    }

    /// Takes a file in the folder of uploads for a pack of the account, or deletes it. `server_name` is the server
    /// it was made of.
    pub(super) async fn admit(&self, user_id: &str, part: PathBuf, server_name: Option<String>) -> Result<String> {
        let checked = async {
            let (json, listing) = index(part.clone()).await?;
            let about = read_about(&json)?;
            // The launcher reads the players' side later, so its files are checked now as well.
            read_index(&json, archive("", 0), &listing.entries, Side::Client)?;
            let plan = read_index(&json, archive("", 0), &listing.entries, Side::Server)?;
            Ok::<_, String>((about, plan))
        };
        let size = tokio::fs::metadata(&part).await.map_or(0, |meta| meta.len());
        let checked = checked.await.map_err(refused);
        let (about, plan) = match self.room_for(user_id, size).await.and(checked) {
            Ok(checked) => checked,
            Err(error) => {
                let _ = tokio::fs::remove_file(&part).await;
                return Err(error);
            }
        };
        let sha512 = self.uploads.keep(part).await?;
        let pack = SavedPack {
            owner_id: user_id.to_owned(),
            sha512: sha512.clone(),
            title: about.name,
            version_name: about.version_id,
            summary: about.summary.unwrap_or_default().trim().chars().take(MAX_SUMMARY).collect(),
            loader: plan.runtime.loader,
            game_version: plan.runtime.game_version,
            size,
            server_name,
            created_at: now(),
        };
        self.library.save(&pack).await?;
        self.tidy_uploads().await;
        Ok(sha512)
    }

    /// Deletes packs that nobody keeps and no server uses.
    pub async fn tidy_uploads(&self) {
        let used = async { tokio::try_join!(self.packs.uploads(), self.library.files()) };
        match used.await {
            Ok((used, kept)) => self.uploads.tidy(used.into_iter().chain(kept).collect()).await,
            Err(error) => log::warn(&format!("uploaded packs were not tidied: {}", error.message())),
        }
    }

    /// Where the file lies on this instance's disk; `None` when it is on the web.
    pub fn local(&self, file: &RemoteFile) -> Option<PathBuf> {
        self.uploads.path(file.url.strip_prefix(GATEWAY_FILE)?)
    }

    pub(super) async fn file_plan(&self, id: &str) -> Result<Plan> {
        let mut plan = self.file_files(id, Side::Server).await?;
        self.drop_client_mods(&mut plan).await;
        Ok(plan)
    }

    pub(super) async fn file_files(&self, id: &str, side: Side) -> Result<Plan> {
        let (json, listing, size) = self.opened(id).await?;
        read_index(&json, archive(id, size), &listing.entries, side).map_err(refused)
    }

    pub(super) async fn file_about(&self, id: &str) -> Result<About> {
        read_about(&self.opened(id).await?.0).map_err(refused)
    }

    pub(super) async fn file_details(&self, id: &str) -> Result<PackDetails> {
        let (about, plan) = (self.file_about(id).await?, self.file_files(id, Side::Server).await?);
        let card = PackCard {
            source: PackSource::File,
            id: id.to_owned(),
            title: about.name,
            summary: about.summary.unwrap_or_default(),
            author: String::new(),
            icon: None,
            art: None,
            downloads: 0,
            updated: String::new(),
            loaders: vec![plan.runtime.loader],
            game_versions: vec![plan.runtime.game_version],
            url: String::new(),
            installable: true,
        };
        Ok(PackDetails { card, body: String::new(), gallery: Vec::new() })
    }

    /// The one version an uploaded file is.
    pub(super) async fn file_version(&self, id: &str) -> Result<PackVersion> {
        let (json, listing, size) = self.opened(id).await?;
        let about = read_about(&json).map_err(refused)?;
        let plan = read_index(&json, archive(id, size), &listing.entries, Side::Server).map_err(refused)?;
        Ok(PackVersion {
            id: id.to_owned(),
            name: about.version_id,
            game_versions: vec![plan.runtime.game_version],
            loaders: vec![plan.runtime.loader],
            channel: "release".into(),
            published: String::new(),
            downloads: 0,
            size,
        })
    }

    async fn opened(&self, id: &str) -> Result<(String, Listing, u64)> {
        let path = self.uploads.path(id).ok_or_else(|| refused(GONE))?;
        let size = tokio::fs::metadata(&path).await.map_err(|_| refused(GONE))?.len();
        let (json, listing) = index(path).await.map_err(refused)?;
        Ok((json, listing, size))
    }
}

impl SharedFiles for PackService {
    fn shared(&self, sha512: &str) -> Option<PathBuf> {
        self.uploads.path(sha512)
    }
}

/// An uploaded file as agents are told of it.
fn archive(id: &str, size: u64) -> RemoteFile {
    RemoteFile { url: format!("{GATEWAY_FILE}{id}"), sha512: Some(id.to_owned()), sha1: None, size }
}

async fn index(path: PathBuf) -> std::result::Result<(String, Listing), String> {
    let mut listing = read_local(path, INDEX).await?;
    match listing.text.take() {
        Some(json) => Ok((json, listing)),
        None if listing.entries.iter().any(|entry| entry == "manifest.json") => Err(CURSE.into()),
        None => Err(NO_INDEX.into()),
    }
}
