//! Technic's part of the catalogue: packs whose authors offer an archive for servers.

use voltrs::Result;

use super::{PackService, iso, refused};
use crate::app::markup::clean_markdown;
use crate::packs::domain::{
    Loader, PackCard, PackDetails, PackQuery, PackSource, PackVersion, Plan, Runtime, Slice, TechnicPack,
};

const NO_ARCHIVE: &str = "The pack's author offers no server files Demand can download.";
const MOVED_ON: &str = "Technic only hands out the newest version of a pack. Reload the page to see it.";
/// For a pack whose author gives its version no name.
const UNNAMED: &str = "latest";

impl PackService {
    /// Technic finds packs by name only and gives one page.
    pub(super) async fn search_technic(&self, query: &PackQuery) -> Result<Slice<PackCard>> {
        if query.filtered() || query.page > 0 {
            return Ok(super::empty());
        }
        let found = self.technic.search(&query.text).await?;
        Ok(Slice { items: found.iter().map(|pack| card(pack)).collect(), more: false })
    }

    pub(super) async fn technic_details(&self, slug: &str) -> Result<PackDetails> {
        let pack = self.technic.pack(slug).await?;
        let body = clean_markdown(pack.description.as_deref().unwrap_or_default());
        Ok(PackDetails { card: card(&pack), body, gallery: Vec::new() })
    }

    pub(super) async fn technic_version(&self, slug: &str) -> Result<PackVersion> {
        let pack = self.technic.pack(slug).await?;
        Ok(PackVersion {
            id: version(&pack).to_owned(),
            name: version(&pack).to_owned(),
            game_versions: vec![pack.game_version()],
            loaders: Vec::new(),
            channel: "release".into(),
            published: published(&pack),
            downloads: 0,
            size: 0,
        })
    }

    pub(super) async fn technic_names(&self, slug: &str) -> Result<(String, String)> {
        let pack = self.technic.pack(slug).await?;
        Ok((pack.display_name.clone(), version(&pack).to_owned()))
    }

    pub(super) async fn technic_plan(&self, slug: &str, wanted: &str) -> Result<Plan> {
        let pack = self.technic.pack(slug).await?;
        if version(&pack) != wanted {
            return Err(refused(MOVED_ON));
        }
        let archive = pack.archive().ok_or_else(|| refused(NO_ARCHIVE))?;
        // The archive brings its loader, which is Forge in nearly all of them; its version is not known.
        let runtime =
            Runtime { loader: Loader::Forge, loader_version: wanted.to_owned(), game_version: pack.game_version() };
        Ok(Plan { server_pack: true, installer: Some(archive), ..Plan::of(runtime) })
    }
}

fn version(pack: &TechnicPack) -> &str {
    pack.version.as_deref().filter(|version| !version.is_empty()).unwrap_or(UNNAMED)
}

/// Technic does not say when a version came out; the author's last post is close to it.
fn published(pack: &TechnicPack) -> String {
    pack.feed.iter().map(|post| post.date).max().map(iso).unwrap_or_default()
}

fn card(pack: &TechnicPack) -> PackCard {
    let picture = |picture: &Option<crate::packs::domain::TechnicPicture>| {
        picture.as_ref().and_then(|picture| picture.url.clone()).filter(|url| url.starts_with("https://"))
    };
    let text = pack.description.as_deref().unwrap_or_default();
    PackCard {
        source: PackSource::Technic,
        id: pack.name.clone(),
        title: pack.display_name.clone(),
        summary: text
            .lines()
            .map(str::trim)
            .find(|line| !line.is_empty())
            .unwrap_or_default()
            .chars()
            .take(200)
            .collect(),
        author: pack.user.clone(),
        icon: picture(&pack.icon).or_else(|| picture(&pack.logo)),
        art: picture(&pack.background),
        downloads: pack.installs,
        updated: published(pack),
        loaders: Vec::new(),
        game_versions: vec![pack.game_version()],
        url: pack.platform_url.clone().unwrap_or_default(),
        installable: pack.archive().is_some(),
    }
}
