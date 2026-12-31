//! Who may start a server by joining it: the owner's choice, and the game's whitelist it can follow.

use demand_eggs::Egg;
use demand_protocol::v1::Feature;
use voltrs::{Error, Result};

use super::BridgeService;
use crate::bridges::domain::{Bridge, BridgeTransport, PlayerIds, WakeList, Wakers};
use crate::servers::application::java_properties;
use crate::servers::domain::Server;

/// The list, and what the owner has to know to change it.
pub struct WakeChoice {
    pub list: WakeList,
    pub ids: PlayerIds,
    /// The bridge's agent is too old: everybody starts the server until it is updated.
    pub outdated: bool,
}

impl BridgeService {
    /// Who starts the server; `None` when no join does, or its game does not say who joins.
    pub async fn wake_choice(&self, server: &Server) -> Result<Option<WakeChoice>> {
        let Some(bridge) = self.bridges.get(&server.id).await?.filter(|bridge| bridge.wakes) else { return Ok(None) };
        let Some(ids) = self.player_ids(server, &bridge).await? else { return Ok(None) };
        let (machines, ways) = (self.machines()?, self.bridges.of_server(&server.id).await?);
        let outdated = ways.iter().any(|way| machines.lacks(&way.machine_id, Feature::WakeList));
        Ok(Some(WakeChoice { list: bridge.wake_list, ids, outdated }))
    }

    /// Counts from the next join on.
    pub async fn choose_wakers(&self, server: &Server, wakers: &str, players: &str) -> Result<()> {
        let Some(choice) = self.wake_choice(server).await? else {
            return Err(Error::bad_request("Players do not start this server."));
        };
        let mut list = choice.list.chosen(choice.ids, wakers, players)?;
        if list.wakers == Wakers::Whitelist {
            match self.read_whitelist(server).await {
                Ok(whitelist) => list.whitelist = whitelist,
                // Asleep, with its files in a backup: what was read before still counts.
                Err(_) if !list.whitelist.is_empty() => {}
                Err(_) => {
                    let message = "The whitelist cannot be read now: start the server once, then choose it";
                    return Err(Error::validation([("wakers", message)]));
                }
            }
        }
        self.bridges.choose_wakers(&server.id, &list).await?;
        self.server_changed(&server.id, None).await
    }

    /// Reads the whitelist again if the server follows it: its files are at hand while it runs and right after.
    pub async fn whitelist_changed(&self, server_id: &str) -> Result<()> {
        let bridge = self.bridges.get(server_id).await?;
        let Some(bridge) = bridge.filter(|bridge| bridge.wake_list.wakers == Wakers::Whitelist) else { return Ok(()) };
        let Some(server) = self.servers()?.find(server_id).await? else { return Ok(()) };
        // Gone again: what was read last still counts.
        let Ok(whitelist) = self.read_whitelist(&server).await else { return Ok(()) };
        if whitelist == bridge.wake_list.whitelist {
            return Ok(());
        }
        self.bridges.keep_whitelist(server_id, &whitelist).await?;
        self.push_ways(server_id).await
    }

    /// Operators too: a whitelist does not keep them out.
    async fn read_whitelist(&self, server: &Server) -> Result<Vec<String>> {
        let lists = self.servers()?.player_lists(server, &*self.machines()?).await?;
        if lists.whitelist_on.is_none() {
            // Not started yet, or put away in a backup: a missing file is no empty whitelist.
            return Err(Error::bad_request("the server's files are not on its machine"));
        }
        let mut names: Vec<String> =
            lists.whitelist.into_iter().chain(lists.operators).map(|entry| entry.name).collect();
        // What a mod or a hand wrote into the file must not break the list apart.
        names.retain(|name| !name.is_empty() && !name.contains(char::is_whitespace));
        names.sort_by_key(|name| name.to_lowercase());
        names.dedup_by(|one, other| one.eq_ignore_ascii_case(other));
        Ok(names)
    }

    /// For the bridge's machine; `None` when everybody's knock counts.
    pub(super) async fn wake_list(
        &self,
        server: &Server,
        bridge: &Bridge,
    ) -> Result<Option<demand_protocol::v1::WakeList>> {
        let Some(players) = bridge.wake_list.players() else { return Ok(None) };
        Ok(self.player_ids(server, bridge).await?.map(|ids| match ids {
            PlayerIds::MinecraftNames => {
                demand_protocol::v1::WakeList { names: players.to_vec(), steam_ids: Vec::new() }
            }
            PlayerIds::SteamIds => demand_protocol::v1::WakeList {
                names: Vec::new(),
                steam_ids: players.iter().filter_map(|id| id.parse().ok()).collect(),
            },
        }))
    }

    async fn player_ids(&self, server: &Server, bridge: &Bridge) -> Result<Option<PlayerIds>> {
        let egg = self.games()?.catalog.egg(&server.egg_id).await?;
        let ids = egg.as_ref().and_then(player_ids);
        // Steam games play over UDP; over TCP alone nobody would ever get in.
        Ok(ids.filter(|ids| *ids == PlayerIds::MinecraftNames || bridge.transport != BridgeTransport::Tcp))
    }
}

/// How players of the game name themselves in what the bridge can read. Only for games tried with it: with a
/// list, a game that connects in another way would never start.
fn player_ids(egg: &Egg) -> Option<PlayerIds> {
    if java_properties(egg).is_some() {
        return Some(PlayerIds::MinecraftNames);
    }
    let rust = egg.startup.iter().any(|startup| startup.command.contains("RustDedicated"));
    let valheim = egg.variables.iter().any(|it| it.env == "SRCDS_APPID" && it.default == VALHEIM);
    (rust || valheim).then_some(PlayerIds::SteamIds)
}

/// The Steam app of its dedicated server.
const VALHEIM: &str = "896660";
