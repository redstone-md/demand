//! Steam games that answer Valve's server queries, and the ports they answer on.

use demand_eggs::Egg;

use super::query::{CountGap, startup, value};

use crate::servers::domain::Server;

/// Games whose players' Steam tickets name the address they joined: Steam refuses them when it sees the server
/// at another one, as behind a bridge.
const BOUND_TICKETS: [&str; 1] = ["RustDedicated"];

pub fn binds_tickets(egg: &Egg) -> bool {
    BOUND_TICKETS.iter().any(|program| startup(egg).contains(program))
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
    // Copies of the egg from before 0.2.7 still set QUERY_PORT.
    ("enshrouded_server", &[Port::Variable("QUERY_PORT"), Port::Game]),
    // The plain egg and the BepInEx one name the variable differently.
    ("VRisingServer", &[Port::Variable("VR_QUERY_PORT"), Port::Variable("QUERY_PORT")]),
    ("serverDZ.cfg", &[Port::Variable("QUERY_PORT")]),
    ("InsurgencyServer", &[Port::Variable("QUERY_PORT")]),
    ("KFGameSteamServer", &[Port::Variable("QUERY_PORT")]),
    ("SquadGameServer", &[Port::Variable("QUERY_PORT")]),
    ("startup_params_server.txt", &[Port::Next]),
    ("srcds.exe", &[Port::Game]),
    ("contagionds", &[Port::Game]),
    ("x64/server_linux -name", &[Port::Next]),
    ("Server_Linux_x64 -config", &[Port::Variable("QUERY_PORT")]),
    ("ConanSandboxServer", &[Port::Variable("QUERY_PORT")]),
    ("DragonsServer", &[Port::Variable("QUERY_PORT")]),
    ("ExfilServer", &[Port::Variable("QUERY_PORT")]),
    ("IcarusServer", &[Port::Variable("QUERY_PORT")]),
    ("HytaleServer.jar", &[Port::Variable("QUERY_PORT")]),
    ("TowerServer", &[Port::Variable("QUERY_PORT")]),
];

const CROSSPLAY_FLAG: &str = "-crossplay";
const CROSSPLAY: &str = "ENABLE_CROSSPLAY";

/// Whether the egg runs a Steam game from the table.
pub fn answers(egg: &Egg) -> bool {
    table(egg).is_some()
}

/// The ports to ask `server` on, in order.
pub fn ports(egg: &Egg, server: &Server) -> Result<Vec<u32>, CountGap> {
    // With crossplay the players meet on PlayFab, and Steam's query port stays silent.
    if startup(egg).contains(CROSSPLAY_FLAG) && value(server, CROSSPLAY).is_none_or(|on| on != "0" && !on.is_empty()) {
        return Err(CountGap::Crossplay);
    }
    let ports: Vec<u32> = table(egg)
        .unwrap_or_default()
        .iter()
        .filter_map(|port| match port {
            Port::Game => Some(server.port),
            Port::Next => server.port.checked_add(1),
            Port::Variable(env) => super::query::port(server, env),
        })
        .map(u32::from)
        .collect();
    if ports.is_empty() { Err(CountGap::QueryPort) } else { Ok(ports) }
}

fn table(egg: &Egg) -> Option<&'static [Port]> {
    let startup = startup(egg);
    STEAM_GAMES.iter().find(|(program, _)| startup.contains(program)).map(|(_, ports)| *ports)
}
