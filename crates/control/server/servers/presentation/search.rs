//! The list of servers with its search and filters. The state of a server is known only to its machine, so
//! the filters run over the servers read, not in the database.

use std::collections::{BTreeMap, HashSet};

use voltrs::prelude::*;

use super::list::views_of;
use super::view::ServerView;
use crate::access::domain::Actor;
use crate::access::presentation::owners::OwnerNames;
use crate::app::{page_number, page_query};
use crate::auth::Auth;
use crate::auth::domain::User;
use crate::auth::presentation::guards::{current_actor, signed_in};
use crate::games::domain::Edition;
use crate::machines::Machines;
use crate::machines::domain::{RunPhase, ServerRun};
use crate::room::presentation::hint::StartHint;
use crate::room::presentation::machine::MachineRoom;
use crate::room::presentation::servers::room_of;
use crate::servers::Servers;
use crate::servers::domain::Server;

const PER_PAGE: usize = 24;
/// Accounts one search looks through for a name.
const MAX_OWNERS: u64 = 1_000;

#[model]
struct ServersPage {
    viewer: User,
    servers: Vec<ServerView>,
    /// What starting each of them would do, in the same order.
    hints: Vec<StartHint>,
    /// The connected machines they can run on, and who holds their memory.
    rooms: Vec<MachineRoom>,
    filter: ServerSearch,
    /// The games of every server the viewer reaches, by name.
    games: Vec<GameCount>,
    /// How many servers the viewer reaches, and how many of them belong to other accounts.
    total: u64,
    others: u64,
    /// How many match the search and the filters.
    found: u64,
    page: u64,
    pages: u64,
}

#[model]
struct GameCount {
    name: String,
    servers: u64,
}

/// What a list is narrowed to; empty fields narrow nothing.
#[model]
struct ServerSearch {
    /// Words of the server's, the game's or the owner's name.
    q: String,
    /// `own` or `others`.
    whose: String,
    game: String,
    /// `on`, `off` or `failed`.
    state: String,
}

impl ServerSearch {
    fn of(ctx: &Ctx) -> Self {
        let field = |name| page_query(ctx, name).unwrap_or_default().trim().to_owned();
        Self { q: field("q"), whose: field("whose"), game: field("game"), state: field("state") }
    }

    fn picks(&self, server: &Server, viewer: &str, owners: &HashSet<String>) -> bool {
        let whose = match self.whose.as_str() {
            "own" => server.owner_id == viewer,
            "others" => server.owner_id != viewer,
            _ => true,
        };
        whose && (self.game.is_empty() || game_of(server) == self.game) && self.names(server, owners)
    }

    /// Every word has to be in the server's or its game's name, unless the search names the owner.
    fn names(&self, server: &Server, owners: &HashSet<String>) -> bool {
        let text = format!("{} {}", server.name, Edition::title(&server.egg_name)).to_lowercase();
        self.q.to_lowercase().split_whitespace().all(|word| text.contains(word)) || owners.contains(&server.owner_id)
    }

    fn state_fits(&self, run: Option<&ServerRun>) -> bool {
        let state = match run {
            Some(run) if run.phase == RunPhase::Failed => "failed",
            Some(run) if run.is_up() => "on",
            _ => "off",
        };
        !matches!(self.state.as_str(), "on" | "off" | "failed") || self.state == state
    }
}

/// "Minecraft" for a server on Paper.
fn game_of(server: &Server) -> String {
    let title = Edition::title(&server.egg_name);
    title.split_once(" · ").map_or(title.as_str(), |(game, _)| game).to_owned()
}

/// The accounts with servers in `servers` whose name matches `q`.
async fn owners_named(ctx: &Ctx, actor: &Actor, q: &str, servers: &[Server]) -> Result<HashSet<String>> {
    if q.is_empty() {
        return Ok(HashSet::new());
    }
    if actor.is_admin() {
        let page = ctx.state::<Auth>().accounts.list(q, 1, MAX_OWNERS).await?;
        return Ok(page.users.into_iter().map(|user| user.id).collect());
    }
    let owners: HashSet<&String> = servers.iter().map(|server| &server.owner_id).collect();
    let (mut names, mut found) = (OwnerNames::default(), HashSet::new());
    for owner in owners {
        let name = names.of(ctx, actor, owner).await?.unwrap_or_default();
        if name.to_lowercase().contains(&q.to_lowercase()) {
            found.insert(owner.clone());
        }
    }
    Ok(found)
}

#[loader("/servers", guard = signed_in)]
async fn list(ctx: Ctx) -> Result<ServersPage> {
    let actor = current_actor(&ctx)?;
    let filter = ServerSearch::of(&ctx);
    let page = page_number(&ctx) as usize;
    let (service, machines) = (&ctx.state::<Servers>().service, &ctx.state::<Machines>().service);

    let all = service.reached(&actor).await?;
    let total = all.len() as u64;
    let others = all.iter().filter(|server| server.owner_id != actor.id()).count() as u64;
    let mut games: BTreeMap<String, u64> = BTreeMap::new();
    for server in &all {
        *games.entry(game_of(server)).or_default() += 1;
    }
    let owners = owners_named(&ctx, &actor, &filter.q, &all).await?;
    let mut found = Vec::new();
    for server in all.into_iter().filter(|server| filter.picks(server, actor.id(), &owners)) {
        if filter.state.is_empty() || filter.state_fits(service.run(&server, machines).await?.as_ref()) {
            found.push(server);
        }
    }

    let pages = found.len().div_ceil(PER_PAGE).max(1);
    let page = page.clamp(1, pages);
    let matching = found.len() as u64;
    let shown = found.into_iter().skip((page - 1) * PER_PAGE).take(PER_PAGE).collect();
    let servers = views_of(&ctx, &actor, shown).await?;
    let (hints, rooms) = room_of(&ctx, &actor, &servers).await?;
    let games = games.into_iter().map(|(name, servers)| GameCount { name, servers }).collect();
    let (page, pages) = (page as u64, pages as u64);
    Ok(ServersPage {
        viewer: actor.user,
        servers,
        hints,
        rooms,
        filter,
        games,
        total,
        others,
        found: matching,
        page,
        pages,
    })
}
