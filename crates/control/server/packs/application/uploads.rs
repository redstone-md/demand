//! Packs made from an uploaded `.mrpack`: read from this instance's disk, and handed to agents by the gateway.

use std::path::PathBuf;

use demand_protocol::GATEWAY_FILE;
use voltrs::{Result, log};

use super::{PackService, refused};
use crate::machines::application::SharedFiles;
use crate::packs::domain::{
    About, INDEX, PackCard, PackDetails, PackSource, PackVersion, Plan, RemoteFile, Side, read_about, read_index,
};
use crate::packs::infrastructure::{Listing, read_local};

const GONE: &str = "This instance does not have the pack's file any more. Upload it again.";
const NO_INDEX: &str = "This is not an .mrpack file: it has no modrinth.index.json.";
const CURSE: &str = "This is a CurseForge pack. Find it in the catalogue instead.";

impl PackService {
    pub async fn append_upload(&self, user_id: &str, upload: &str, offset: u64, content: &[u8]) -> Result<()> {
        self.uploads.append(user_id, upload, offset, content).await
    }

    pub async fn discard_upload(&self, user_id: &str, upload: &str) -> Result<()> {
        self.uploads.discard(user_id, upload).await
    }

    /// Keeps a finished upload that is a pack; returns its id.
    pub async fn finish_upload(&self, user_id: &str, upload: &str) -> Result<String> {
        let part = self.uploads.part(user_id, upload)?;
        let checked = async {
            let (json, listing) = index(part.clone()).await?;
            read_about(&json)?;
            // The launcher reads the players' side later, so its files are checked now as well.
            for side in [Side::Server, Side::Client] {
                read_index(&json, archive("", 0), &listing.entries, side)?;
            }
            Ok::<_, String>(())
        };
        if let Err(reason) = checked.await {
            self.uploads.discard(user_id, upload).await?;
            return Err(refused(reason));
        }
        let kept = self.uploads.keep(part).await?;
        self.tidy_uploads().await;
        Ok(kept)
    }

    /// Deletes packs that were uploaded and never used, or whose servers are gone.
    pub async fn tidy_uploads(&self) {
        match self.packs.uploads().await {
            Ok(used) => self.uploads.tidy(used.into_iter().collect()).await,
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
