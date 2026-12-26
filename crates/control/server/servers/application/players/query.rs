//! Which query counts an egg's players, and what it needs from the server's settings.
//!
//! A game is listed only when its answer is known to carry the real count: a wrong guess would show an
//! empty server and put it to sleep with people on it.

use demand_eggs::Egg;
use demand_protocol::v1::PlayerQuery;
use voltrs::prelude::*;

use super::steam;
use crate::servers::application::java_properties;
use crate::servers::domain::{Server, ServerVariable};

/// How a game reports its players.
#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum PlayerSource {
    /// Minecraft Java: a count, a limit and up to 12 names.
    Minecraft,
    /// Minecraft Bedrock: a count and a limit, never names.
    Bedrock,
    /// A Steam game: a count, a limit, and names in some games.
    Steam,
    Palworld,
    Satisfactory,
    ArkAscended,
    Teamspeak,
    Mumble,
    /// Quake 3 and its descendants: a count without bots and a limit.
    Quake,
    Factorio,
    /// Vanilla and tModLoader.
    Terraria,
    Tshock,
    DontStarve,
}

impl PlayerSource {
    pub fn query(self) -> PlayerQuery {
        match self {
            Self::Minecraft => PlayerQuery::MinecraftSlp,
            Self::Bedrock => PlayerQuery::BedrockPing,
            Self::Steam => PlayerQuery::A2s,
            Self::Palworld => PlayerQuery::Palworld,
            Self::Satisfactory => PlayerQuery::Satisfactory,
            Self::ArkAscended => PlayerQuery::ArkAscended,
            Self::Teamspeak => PlayerQuery::Teamspeak,
            Self::Mumble => PlayerQuery::Mumble,
            Self::Quake => PlayerQuery::Quake,
            Self::Factorio => PlayerQuery::FactorioConsole,
            Self::Terraria => PlayerQuery::TerrariaConsole,
            Self::Tshock => PlayerQuery::TshockConsole,
            Self::DontStarve => PlayerQuery::DontStarveConsole,
        }
    }
}

/// Why an online server has no player count.
#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum CountGap {
    /// Demand knows no query for this game.
    Unsupported,
    /// Valheim answers no queries with crossplay on.
    Crossplay,
    /// The egg variable with the query port is empty or no port.
    QueryPort,
    /// The game's own API, which is asked for the players, is off.
    Api,
    /// The administrator's password, which the query signs in with, is not set.
    Password,
    /// TeamSpeak's plain ServerQuery is off.
    QueryProtocol,
    /// tModLoader answers in another language than English.
    Language,
    /// Satisfactory has not answered; with a password for joining it wants a token.
    Token,
    /// The machine's agent is older than this query.
    OldAgent,
    /// The game has not answered yet, or stopped answering.
    NoAnswer,
}

/// Games by a part of their start command.
const PROGRAMS: &[(&str, PlayerSource)] = &[
    ("bedrock_server", PlayerSource::Bedrock),
    ("PocketMine-MP.phar", PlayerSource::Bedrock),
    ("powernukkitx.jar", PlayerSource::Bedrock),
    ("PalServer-Linux", PlayerSource::Palworld),
    ("-Linux-Shipping FactoryGame", PlayerSource::Satisfactory),
    ("ArkAscendedServer", PlayerSource::ArkAscended),
    ("ts3server", PlayerSource::Teamspeak),
    ("mumble-server", PlayerSource::Mumble),
    ("oa_ded.x86_64", PlayerSource::Quake),
    ("Quake3-UrT-Ded", PlayerSource::Quake),
    ("wopded.x86_64", PlayerSource::Quake),
    ("daemonded", PlayerSource::Quake),
    ("etlded", PlayerSource::Quake),
    ("xonotic-linux64-dedicated", PlayerSource::Quake),
    ("bin/x64/factorio", PlayerSource::Factorio),
    ("TerrariaServer.bin", PlayerSource::Terraria),
    ("tModLoaderServer", PlayerSource::Terraria),
    ("TShock.Server", PlayerSource::Tshock),
    ("dontstarve_dedicated_server", PlayerSource::DontStarve),
];

const PALWORLD_API: &str = "REST_API_ENABLED";
const PALWORLD_PORT: &str = "REST_API_PORT";
const PALWORLD_PASSWORD: &str = "ADMIN_PASSWORD";
const SATISFACTORY_TOKEN: &str = "SERVER_API_TOKEN";
const ARK_PORT: &str = "RCON_PORT";
const ARK_PASSWORD: &str = "ARK_ADMIN_PASSWORD";
const TEAMSPEAK_PORT: &str = "QUERY_PORT";
const TEAMSPEAK_PASSWORD: &str = "SERVERADMIN_PASSWORD";
const TEAMSPEAK_PROTOCOLS: &str = "QUERY_PROTOCOLS_VAR";
/// tModLoader's language flag; 1 is English.
const TERRARIA_LANGUAGE_FLAG: &str = "-lang {{LANGUAGE}}";
const TERRARIA_LANGUAGE: &str = "LANGUAGE";
const ENGLISH: &str = "1";

/// Gives a new TeamSpeak server an administrator password when its owner typed none. TeamSpeak would make one up
/// and print it once, and Demand could neither count people nor show the channels.
pub fn fill_password(egg: &Egg, variables: &mut Vec<ServerVariable>) {
    if player_source(egg) != Some(PlayerSource::Teamspeak) {
        return;
    }
    let rules = egg.variables.iter().filter(|variable| variable.env == TEAMSPEAK_PASSWORD).flat_map(|v| &v.rules);
    let longest = rules.filter_map(|rule| rule.strip_prefix("max:")?.parse().ok()).min().unwrap_or(usize::MAX);
    let mut value = uuid::Uuid::new_v4().simple().to_string();
    value.truncate(longest);
    match variables.iter_mut().find(|variable| variable.env == TEAMSPEAK_PASSWORD) {
        Some(variable) if variable.value.is_empty() => variable.value = value,
        Some(_) => {}
        None => variables.push(ServerVariable { env: TEAMSPEAK_PASSWORD.to_owned(), value }),
    }
}

/// What the agent needs to count a server's players.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Probe {
    /// `Unspecified` leaves the count unknown, so the server never stops for being empty.
    pub query: PlayerQuery,
    /// Empty for the server's own port.
    pub ports: Vec<u32>,
    /// The egg variable with the password or token; empty for none.
    pub secret: &'static str,
}

/// How the egg's game reports players; `None` when Demand cannot count them.
pub fn player_source(egg: &Egg) -> Option<PlayerSource> {
    if java_properties(egg).is_some() {
        return Some(PlayerSource::Minecraft);
    }
    let startup = startup(egg);
    let found = PROGRAMS.iter().find(|(program, _)| startup.contains(program)).map(|(_, source)| *source);
    match found {
        // The game switches its API on by a variable that Palworld eggs from elsewhere lack.
        Some(PlayerSource::Palworld) if egg.variables.iter().all(|variable| variable.env != PALWORLD_API) => None,
        Some(source) => Some(source),
        None => steam::answers(egg).then_some(PlayerSource::Steam),
    }
}

/// The query the agent runs for `server`.
pub fn probe(egg: &Egg, server: &Server) -> Probe {
    resolve(egg, server).unwrap_or_default()
}

/// Why `server` has no count now, given the queries its machine's agent can run.
pub fn count_gap(egg: &Egg, server: &Server, agent: &[PlayerQuery]) -> CountGap {
    match resolve(egg, server) {
        Err(gap) => gap,
        Ok(probe) if !agent.contains(&probe.query) => CountGap::OldAgent,
        Ok(probe) if probe.query == PlayerQuery::Satisfactory => CountGap::Token,
        Ok(_) => CountGap::NoAnswer,
    }
}

fn resolve(egg: &Egg, server: &Server) -> Result<Probe, CountGap> {
    let source = player_source(egg).ok_or(CountGap::Unsupported)?;
    let on = |ports: Vec<u32>, secret| Ok(Probe { query: source.query(), ports, secret });
    let signed_in = |port_in, password| {
        let port = port(server, port_in).ok_or(CountGap::QueryPort)?;
        value(server, password).filter(|text| !text.is_empty()).ok_or(CountGap::Password)?;
        on(vec![port.into()], password)
    };
    match source {
        PlayerSource::Steam => on(steam::ports(egg, server)?, ""),
        PlayerSource::Palworld if value(server, PALWORLD_API) != Some("True") => Err(CountGap::Api),
        PlayerSource::Palworld => signed_in(PALWORLD_PORT, PALWORLD_PASSWORD),
        PlayerSource::ArkAscended => signed_in(ARK_PORT, ARK_PASSWORD),
        PlayerSource::Teamspeak
            if value(server, TEAMSPEAK_PROTOCOLS)
                .is_some_and(|names| !names.split(',').any(|it| it.trim() == "raw")) =>
        {
            Err(CountGap::QueryProtocol)
        }
        PlayerSource::Teamspeak => signed_in(TEAMSPEAK_PORT, TEAMSPEAK_PASSWORD),
        PlayerSource::Satisfactory => on(Vec::new(), SATISFACTORY_TOKEN),
        PlayerSource::Terraria
            if startup(egg).contains(TERRARIA_LANGUAGE_FLAG) && value(server, TERRARIA_LANGUAGE) != Some(ENGLISH) =>
        {
            Err(CountGap::Language)
        }
        _ => on(Vec::new(), ""),
    }
}

/// The value of the egg variable `env`, `None` when the server has none.
pub fn value<'a>(server: &'a Server, env: &str) -> Option<&'a str> {
    server.variables.iter().find(|variable| variable.env == env).map(|variable| variable.value.trim())
}

/// The port in the egg variable `env`.
pub fn port(server: &Server, env: &str) -> Option<u16> {
    value(server, env)?.parse().ok().filter(|port| *port != 0)
}

/// The command servers of this egg start with.
pub fn startup(egg: &Egg) -> &str {
    egg.startup.first().map_or("", |command| command.command.as_str())
}

#[cfg(test)]
mod tests;
