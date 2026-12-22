//! Which query counts an egg's players, and on which ports the game answers it.
//!
//! A game is listed only when its answer is known to carry the real count: a wrong guess would show an
//! empty server and put it to sleep with people on it.

use demand_eggs::Egg;
use demand_protocol::v1::PlayerQuery;
use voltrs::prelude::*;

use crate::servers::application::java_properties;
use crate::servers::domain::Server;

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
}

impl PlayerSource {
    pub fn query(self) -> PlayerQuery {
        match self {
            Self::Minecraft => PlayerQuery::MinecraftSlp,
            Self::Bedrock => PlayerQuery::BedrockPing,
            Self::Steam => PlayerQuery::A2s,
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
    /// The machine's agent is older than this query.
    OldAgent,
    /// The game has not answered yet, or stopped answering.
    NoAnswer,
}

/// Where a Steam game answers queries, relative to the server's port.
#[derive(Clone, Copy)]
enum Port {
    Game,
    /// The port after the game's.
    Next,
    /// The egg variable that sets it.
    Variable(&'static str),
}

/// Steam games by a part of their start command, with the ports to try in order.
const STEAM_GAMES: &[(&str, &[Port])] = &[
    ("srcds_run", &[Port::Game]),
    ("hlds_run", &[Port::Game]),
    ("svends_run", &[Port::Game]),
    ("linuxsteamrt64/cs2", &[Port::Game]),
    ("ProjectZomboid64", &[Port::Game]),
    ("Unturned_Headless", &[Port::Game, Port::Next]),
    ("7DaysToDieServer", &[Port::Next, Port::Game]),
    ("valheim_server", &[Port::Next]),
    ("RustDedicated", &[Port::Variable("QUERY_PORT")]),
    ("ShooterGameServer", &[Port::Variable("QUERY_PORT")]),
    ("enshrouded_server", &[Port::Variable("QUERY_PORT")]),
    // The plain egg and the BepInEx one name the variable differently.
    ("VRisingServer", &[Port::Variable("VR_QUERY_PORT"), Port::Variable("QUERY_PORT")]),
    ("serverDZ.cfg", &[Port::Variable("QUERY_PORT")]),
    ("InsurgencyServer", &[Port::Variable("QUERY_PORT")]),
    ("KFGameSteamServer", &[Port::Variable("QUERY_PORT")]),
    ("SquadGameServer", &[Port::Variable("QUERY_PORT")]),
    ("startup_params_server.txt", &[Port::Next]),
];

const BEDROCK: &str = "bedrock_server";
const CROSSPLAY_FLAG: &str = "-crossplay";
const CROSSPLAY: &str = "ENABLE_CROSSPLAY";

/// How the egg's game reports players; `None` when Demand cannot count them.
pub fn player_source(egg: &Egg) -> Option<PlayerSource> {
    if java_properties(egg).is_some() {
        return Some(PlayerSource::Minecraft);
    }
    if startup(egg).contains(BEDROCK) {
        return Some(PlayerSource::Bedrock);
    }
    steam_ports(egg).map(|_| PlayerSource::Steam)
}

/// The query the agent runs for `server` and the ports it tries. `Unspecified` leaves the count unknown, so
/// the server never stops for being empty.
pub fn probe(egg: &Egg, server: &Server) -> (PlayerQuery, Vec<u32>) {
    match resolve(egg, server) {
        Ok((source, ports)) => (source.query(), ports),
        Err(_) => (PlayerQuery::Unspecified, Vec::new()),
    }
}

/// Why `server` has no count now, given the queries its machine's agent can run.
pub fn count_gap(egg: &Egg, server: &Server, agent: &[PlayerQuery]) -> CountGap {
    match resolve(egg, server) {
        Err(gap) => gap,
        Ok((source, _)) if !agent.contains(&source.query()) => CountGap::OldAgent,
        Ok(_) => CountGap::NoAnswer,
    }
}

fn resolve(egg: &Egg, server: &Server) -> Result<(PlayerSource, Vec<u32>), CountGap> {
    let source = player_source(egg).ok_or(CountGap::Unsupported)?;
    if source != PlayerSource::Steam {
        return Ok((source, Vec::new()));
    }
    let value = |env: &str| server.variables.iter().find(|variable| variable.env == env).map(|v| v.value.trim());
    // With crossplay the players meet on PlayFab, and Steam's query port stays silent.
    if startup(egg).contains(CROSSPLAY_FLAG) && value(CROSSPLAY).is_none_or(|on| on != "0" && !on.is_empty()) {
        return Err(CountGap::Crossplay);
    }
    let ports: Vec<u32> = steam_ports(egg)
        .unwrap_or_default()
        .iter()
        .filter_map(|port| match port {
            Port::Game => Some(server.port),
            Port::Next => server.port.checked_add(1),
            Port::Variable(env) => value(env)?.parse().ok().filter(|port| *port != 0),
        })
        .map(u32::from)
        .collect();
    if ports.is_empty() { Err(CountGap::QueryPort) } else { Ok((source, ports)) }
}

fn steam_ports(egg: &Egg) -> Option<&'static [Port]> {
    let startup = startup(egg);
    STEAM_GAMES.iter().find(|(program, _)| startup.contains(program)).map(|(_, ports)| *ports)
}

/// The command servers of this egg start with.
fn startup(egg: &Egg) -> &str {
    egg.startup.first().map_or("", |command| command.command.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::servers::domain::{ServerState, ServerVariable};

    const BUILTIN_EGGS: [&str; 10] = [
        include_str!("../../../../eggs/minecraft-paper.json"),
        include_str!("../../../../eggs/minecraft-bedrock.json"),
        include_str!("../../../../eggs/minecraft-velocity.json"),
        include_str!("../../../../eggs/rust.json"),
        include_str!("../../../../eggs/v-rising.json"),
        include_str!("../../../../eggs/valheim.json"),
        include_str!("../../../../eggs/7-days-to-die.json"),
        include_str!("../../../../eggs/enshrouded.json"),
        include_str!("../../../../eggs/satisfactory.json"),
        include_str!("../../../../eggs/factorio.json"),
    ];

    /// The built-in egg `name` and a server of it on `port` with the egg's defaults, `changed` on top.
    fn server(name: &str, port: u16, changed: &[(&str, &str)]) -> (Egg, Server) {
        let egg = BUILTIN_EGGS.iter().map(|source| Egg::parse(source).unwrap()).find(|egg| egg.name == name).unwrap();
        let value = |env: &str, default: &str| {
            changed.iter().find(|(changed, _)| *changed == env).map_or(default, |(_, value)| *value).to_owned()
        };
        let variables = egg.variables.iter();
        let server = Server {
            id: "s1".into(),
            owner_id: "u1".into(),
            name: name.into(),
            egg_id: egg.id.to_string(),
            egg_name: egg.name.clone(),
            image: String::new(),
            memory_mb: 2048,
            machine_id: None,
            auto_placed: false,
            auto_spot: false,
            port,
            idle_after: 10,
            idle_policy: None,
            auto_restart: false,
            restore_pending: false,
            eula_accepted: false,
            variables: variables
                .map(|v| ServerVariable { env: v.env.clone(), value: value(&v.env, &v.default) })
                .collect(),
            state: ServerState::Archived,
            created_at: 0,
            updated_at: 0,
        };
        (egg, server)
    }

    #[test]
    fn built_in_games_are_asked_on_the_port_they_answer() {
        let a2s = |ports: &[u32]| (PlayerQuery::A2s, ports.to_vec());
        for (name, port, changed, expected) in [
            ("Paper", 25565, &[][..], (PlayerQuery::MinecraftSlp, vec![])),
            ("Vanilla Bedrock", 19132, &[], (PlayerQuery::BedrockPing, vec![])),
            ("Rust", 28015, &[], a2s(&[27017])),
            ("Rust", 28015, &[("QUERY_PORT", "28020")], a2s(&[28020])),
            ("V Rising", 9876, &[], a2s(&[9877])),
            ("Valheim", 2456, &[("ENABLE_CROSSPLAY", "0")], a2s(&[2457])),
            ("7 Days To Die", 26900, &[], a2s(&[26901, 26900])),
            // No query, or none that is known to count: the server must never look empty.
            ("Valheim", 2456, &[], (PlayerQuery::Unspecified, vec![])),
            ("Enshrouded", 15636, &[], (PlayerQuery::Unspecified, vec![])),
            ("Rust", 28015, &[("QUERY_PORT", "none")], (PlayerQuery::Unspecified, vec![])),
            ("Satisfactory", 7777, &[], (PlayerQuery::Unspecified, vec![])),
            ("Velocity", 25577, &[], (PlayerQuery::Unspecified, vec![])),
        ] {
            let (egg, server) = server(name, port, changed);
            assert_eq!(probe(&egg, &server), expected, "{name} {changed:?}");
        }
    }

    #[test]
    fn a_missing_count_is_explained() {
        let old = [PlayerQuery::MinecraftSlp];
        let new = [PlayerQuery::MinecraftSlp, PlayerQuery::BedrockPing, PlayerQuery::A2s];
        let gap = |name, agent: &[PlayerQuery]| {
            let (egg, server) = server(name, 7000, &[]);
            count_gap(&egg, &server, agent)
        };
        assert_eq!(gap("Rust", &old), CountGap::OldAgent);
        assert_eq!(gap("Rust", &new), CountGap::NoAnswer);
        assert_eq!(gap("Paper", &old), CountGap::NoAnswer);
        assert_eq!(gap("Valheim", &new), CountGap::Crossplay);
        assert_eq!(gap("Enshrouded", &new), CountGap::QueryPort);
        assert_eq!(gap("Factorio", &new), CountGap::Unsupported);
    }
}
