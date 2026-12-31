//! The launcher tab as the page and agents see it.

use std::net::IpAddr;

use url::{Host, Url};
use voltrs::prelude::*;

use crate::launcher::application::{BuildPhase, BuildState};
use crate::launcher::domain::{Backdrop, Content, Invite, LauncherServer, Player, Scene, SkinPart, Texture};

/// Why players cannot use the panel's address in the launcher.
#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum AddressProblem {
    /// It leads to the reader's own computer.
    Local,
    /// The launcher takes plain HTTP only inside a home network.
    Insecure,
}

#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum FilesState {
    /// The server's machine has to answer first.
    Waiting,
    Gathering,
    Ready,
    Failed,
}

/// What players get for this server.
#[model]
pub struct FilesView {
    pub state: FilesState,
    /// Files read so far to learn their checksum, and how many there are; 0 of 0 while looking around.
    pub done: u32,
    pub total: u32,
    pub error: Option<String>,
    /// `fabric`, `quilt`, `forge` or `neoforge`; `None` without mods.
    pub loader: Option<String>,
    pub loader_version: String,
    /// Empty before the files were gathered once.
    pub game_version: String,
    pub mods: u32,
    /// Mods players switch on themselves.
    pub optional: u32,
    pub bytes: u64,
    /// Unix seconds.
    pub built_at: Option<i64>,
    /// Mods players have to do without.
    pub missing: Vec<MissingView>,
}

#[model]
pub struct MissingView {
    pub name: String,
    pub url: Option<String>,
}

#[model]
pub struct LauncherPlayerView {
    pub id: String,
    pub name: String,
    pub blocked: bool,
    /// Unix seconds.
    pub created_at: i64,
    pub seen_at: Option<i64>,
    pub skin_url: Option<String>,
    /// The skin was chosen for the player; otherwise it is the one of the Minecraft account with this name, or Steve's.
    pub own_skin: bool,
    /// The skin has thin arms.
    pub slim: bool,
    pub cape_url: Option<String>,
}

#[model]
pub struct PlayerInviteView {
    pub id: String,
    pub code: String,
    /// The one name it is for.
    pub name: Option<String>,
    pub uses_left: u32,
    pub expires_at: i64,
}

/// Who may play through the launcher, on every server in it.
#[model]
pub struct PeopleView {
    pub players: Vec<LauncherPlayerView>,
    pub invites: Vec<PlayerInviteView>,
}

#[model]
pub struct LauncherView {
    /// The launcher lists only the servers of the account that set the panel up.
    pub available: bool,
    /// What players enter in the launcher.
    pub address: String,
    pub problem: Option<AddressProblem>,
    pub enabled: bool,
    pub description: String,
    pub own_mods: bool,
    pub own_resource_packs: bool,
    pub own_shaders: bool,
    pub starts: bool,
    /// The landscape of the launcher chosen for the server; `None` while it shows `banner`.
    pub scene: Option<Scene>,
    /// What stands behind the server without a chosen landscape.
    pub banner: Option<Backdrop>,
    pub files: Option<FilesView>,
    /// The server checks Mojang accounts now, so its players would come back as new ones; `None` when unknown.
    pub checks_accounts: Option<bool>,
    /// A player who joins while it sleeps starts it and waits, so nobody has to press Play twice.
    pub wakes: bool,
    /// `None` for a viewer who may not manage members.
    pub people: Option<PeopleView>,
}

impl LauncherView {
    pub fn new(address: &str, stored: Option<LauncherServer>) -> Self {
        let stored = stored.as_ref();
        let (address, problem) = self::address(address);
        Self {
            available: true,
            address,
            problem,
            enabled: stored.is_some_and(|server| server.enabled),
            description: stored.map(|server| server.description.clone()).unwrap_or_default(),
            own_mods: stored.is_some_and(|server| server.own_mods),
            own_resource_packs: stored.is_none_or(|server| server.own_resource_packs),
            own_shaders: stored.is_none_or(|server| server.own_shaders),
            starts: stored.is_none_or(|server| server.starts),
            scene: stored.and_then(|server| server.scene),
            banner: None,
            files: None,
            checks_accounts: None,
            wakes: false,
            people: None,
        }
    }
}

impl FilesView {
    pub fn new(content: Option<&Content>, build: Option<BuildState>) -> Self {
        let (mut done, mut total, mut error) = (0, 0, None);
        let state = match build.map(|build| build.phase) {
            Some(BuildPhase::Gathering) => FilesState::Gathering,
            Some(BuildPhase::Reading { done: read, total: all }) => {
                (done, total) = (read, all);
                FilesState::Gathering
            }
            Some(BuildPhase::Failed(text)) => {
                error = Some(text);
                FilesState::Failed
            }
            Some(BuildPhase::Waiting) => FilesState::Waiting,
            Some(BuildPhase::Done) | None if content.is_some() => FilesState::Ready,
            // Demand has just started and looks at the servers in a moment.
            Some(BuildPhase::Done) | None => FilesState::Gathering,
        };
        let engine = content.map(|content| &content.engine);
        let missing = content.into_iter().flat_map(|content| &content.missing);
        Self {
            state,
            done,
            total,
            error,
            loader: engine.and_then(|engine| engine.loader).map(|loader| loader.as_str().to_owned()),
            loader_version: engine.map(|engine| engine.loader_version.clone()).unwrap_or_default(),
            game_version: engine.map(|engine| engine.game_version.clone()).unwrap_or_default(),
            mods: content.map_or(0, |content| u32::try_from(content.mods()).unwrap_or(u32::MAX)),
            optional: content.map_or(0, |content| {
                let optional = content.files.iter().filter(|file| file.optional && file.about.is_some());
                u32::try_from(optional.count()).unwrap_or(u32::MAX)
            }),
            bytes: content.map_or(0, |content| content.files.iter().map(|file| file.size).sum()),
            built_at: content.map(|content| content.built_at),
            missing: missing.map(|mod_| MissingView { name: mod_.name.clone(), url: mod_.url.clone() }).collect(),
        }
    }
}

impl LauncherPlayerView {
    pub fn new(player: Player, worn: &[Texture]) -> Self {
        let on = |part: SkinPart| worn.iter().find(|worn| worn.player_id == player.id && worn.part == part);
        let (skin, cape) = (on(SkinPart::Skin), on(SkinPart::Cape));
        let picture = |texture: &Texture| format!("/api/yggdrasil/textures/{}", texture.sha256);
        let (skin_url, slim, cape_url) = (skin.map(picture), skin.is_some_and(|skin| skin.slim), cape.map(picture));
        let own_skin = skin.is_some_and(|skin| skin.own);
        let Player { id, name, blocked, created_at, seen_at, .. } = player;
        Self { id, name, blocked, created_at, seen_at, skin_url, own_skin, slim, cape_url }
    }
}

impl From<Invite> for PlayerInviteView {
    fn from(invite: Invite) -> Self {
        let Invite { id, code, name, uses_left, expires_at, .. } = invite;
        Self { id, code, name, uses_left, expires_at }
    }
}

/// The panel's address as players enter it, and what is wrong with it.
pub fn address(address: &str) -> (String, Option<AddressProblem>) {
    (address.strip_prefix("https://").unwrap_or(address).to_owned(), problem(address))
}

fn problem(address: &str) -> Option<AddressProblem> {
    let url = Url::parse(address).ok()?;
    let ip = match url.host()? {
        Host::Domain("localhost") => return Some(AddressProblem::Local),
        Host::Domain(_) => None,
        Host::Ipv4(ip) => Some(IpAddr::V4(ip)),
        Host::Ipv6(ip) => Some(IpAddr::V6(ip)),
    };
    if ip.is_some_and(|ip| ip.is_loopback()) {
        return Some(AddressProblem::Local);
    }
    let at_home = matches!(ip, Some(IpAddr::V4(ip)) if ip.is_private());
    (url.scheme() != "https" && !at_home).then_some(AddressProblem::Insecure)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_the_launcher_refuses_is_named() {
        assert_eq!(problem("https://play.example.com"), None);
        assert_eq!(problem("http://192.168.1.5:3000"), None);
        assert_eq!(problem("http://localhost:3000"), Some(AddressProblem::Local));
        assert_eq!(problem("http://play.example.com"), Some(AddressProblem::Insecure));
    }
}
