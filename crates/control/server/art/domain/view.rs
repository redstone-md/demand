use voltrs::prelude::*;

use super::{ArtChoice, ArtScope, ArtSlot, ArtSource, Asset, game_named};

/// The pictures of a server or an egg. A server's own choice wins over its egg's, which wins over Steam's.
/// Addresses are the panel's own; one can still answer 404, such as Steam's while the panel is offline.
#[model]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ArtView {
    /// About 3:1. `None` when a preset is chosen or the game has no known artwork.
    pub banner_url: Option<String>,
    /// 2:3, always the game's.
    pub cover_url: Option<String>,
    pub icon_url: Option<String>,
    /// A design the UI draws instead of a picture.
    pub banner_preset: Option<String>,
    pub icon_preset: Option<String>,
    /// The server or the egg itself has a choice, a preset or an upload, that a reset would drop; false for
    /// what a server takes from its egg.
    pub custom_banner: bool,
    pub custom_icon: bool,
}

/// What a view is asked for: a server with its egg, or an egg alone.
#[derive(Clone, Copy, Debug)]
pub struct Subject<'a> {
    pub server_id: Option<&'a str>,
    pub egg_id: &'a str,
    /// The egg's name, which tells the game.
    pub egg_name: &'a str,
}

/// One slot after the layers are resolved.
#[derive(Default)]
struct Shown {
    url: Option<String>,
    preset: Option<String>,
    own: bool,
}

impl ArtView {
    /// The banner as one address, for programs that do not draw the designs themselves.
    pub fn banner(&self) -> Option<String> {
        let design = self.banner_preset.as_ref().map(|design| format!("/presets/{design}-banner.webp"));
        self.banner_url.clone().or(design)
    }

    /// Lays the choices of `subject` found in `choices` over the game's artwork; `steam` is off when the
    /// instance does not fetch it.
    pub fn resolve(subject: Subject, choices: &[ArtChoice], steam: bool) -> Self {
        let game = if steam { game_named(subject.egg_name) } else { None };
        let slot = |slot: ArtSlot, asset: Asset| {
            let chosen = |scope: ArtScope, id: &str| {
                choices.iter().find(|c| c.scope == scope && c.slot == slot && c.subject_id == id).map(|c| &c.source)
            };
            let server = subject.server_id.and_then(|id| chosen(ArtScope::Server, id));
            let egg = chosen(ArtScope::Egg, subject.egg_id);
            let own = if subject.server_id.is_some() { server.is_some() } else { egg.is_some() };
            match server.or(egg) {
                Some(ArtSource::Preset(preset)) => Shown { url: None, preset: Some(preset.clone()), own },
                Some(ArtSource::Image(id)) => Shown { url: Some(format!("/art/custom/{id}")), preset: None, own },
                None => Shown { url: game.map(|game| game.url(asset)), ..Shown::default() },
            }
        };
        let (banner, icon) = (slot(ArtSlot::Banner, Asset::Banner), slot(ArtSlot::Icon, Asset::Icon));
        Self {
            banner_url: banner.url,
            cover_url: game.map(|game| game.url(Asset::Cover)),
            icon_url: icon.url,
            banner_preset: banner.preset,
            icon_preset: icon.preset,
            custom_banner: banner.own,
            custom_icon: icon.own,
        }
    }
}
