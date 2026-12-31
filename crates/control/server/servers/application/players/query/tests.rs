use super::*;
use crate::servers::domain::{ServerState, ServerVariable};

const BUILTIN_EGGS: [&str; 18] = [
    include_str!("../../../../../eggs/minecraft-paper.json"),
    include_str!("../../../../../eggs/minecraft-bedrock.json"),
    include_str!("../../../../../eggs/minecraft-velocity.json"),
    include_str!("../../../../../eggs/rust.json"),
    include_str!("../../../../../eggs/v-rising.json"),
    include_str!("../../../../../eggs/valheim.json"),
    include_str!("../../../../../eggs/7-days-to-die.json"),
    include_str!("../../../../../eggs/enshrouded.json"),
    include_str!("../../../../../eggs/satisfactory.json"),
    include_str!("../../../../../eggs/factorio.json"),
    include_str!("../../../../../eggs/palworld.json"),
    include_str!("../../../../../eggs/ark-survival-ascended.json"),
    include_str!("../../../../../eggs/teamspeak3.json"),
    include_str!("../../../../../eggs/mumble.json"),
    include_str!("../../../../../eggs/terraria.json"),
    include_str!("../../../../../eggs/terraria-tmodloader.json"),
    include_str!("../../../../../eggs/terraria-tshock.json"),
    include_str!("../../../../../eggs/dont-starve-together.json"),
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
        auto_cloud: false,
        port,
        idle_after: 10,
        idle_policy: None,
        auto_restart: false,
        own_ports: Vec::new(),
        restore_pending: false,
        eula_accepted: false,
        variables: variables.map(|v| ServerVariable { env: v.env.clone(), value: value(&v.env, &v.default) }).collect(),
        state: ServerState::Archived,
        created_at: 0,
        updated_at: 0,
    };
    (egg, server)
}

#[test]
fn built_in_games_are_asked_on_the_port_they_answer() {
    let a2s = |ports: &[u32]| Probe { query: PlayerQuery::A2s, ports: ports.to_vec(), secret: "" };
    let own = |query| Probe { query, ports: vec![], secret: "" };
    let unknown = Probe::default;
    for (name, port, changed, expected) in [
        ("Paper", 25565, &[][..], own(PlayerQuery::MinecraftSlp)),
        ("Vanilla Bedrock", 19132, &[], own(PlayerQuery::BedrockPing)),
        ("Rust", 28015, &[], a2s(&[27017])),
        ("Rust", 28015, &[("QUERY_PORT", "28020")], a2s(&[28020])),
        ("V Rising", 9876, &[], a2s(&[9877])),
        ("Valheim", 2456, &[("ENABLE_CROSSPLAY", "0")], a2s(&[2457])),
        ("Enshrouded", 15637, &[], a2s(&[15637])),
        ("7 Days To Die", 26900, &[], a2s(&[26901, 26900])),
        ("Mumble Server", 64738, &[], own(PlayerQuery::Mumble)),
        ("Factorio", 34197, &[], own(PlayerQuery::FactorioConsole)),
        ("Terraria Vanilla", 7777, &[], own(PlayerQuery::TerrariaConsole)),
        ("tModloader", 7777, &[], own(PlayerQuery::TerrariaConsole)),
        ("tshock", 7777, &[], own(PlayerQuery::TshockConsole)),
        ("Don't Starve Together", 10999, &[], own(PlayerQuery::DontStarveConsole)),
        // No query, or none that is known to count: the server must never look empty.
        ("Valheim", 2456, &[], unknown()),
        ("Rust", 28015, &[("QUERY_PORT", "none")], unknown()),
        ("Velocity", 25577, &[], unknown()),
    ] {
        let (egg, server) = server(name, port, changed);
        assert_eq!(probe(&egg, &server), expected, "{name} {changed:?}");
    }
}

#[test]
fn a_copy_of_the_old_enshrouded_egg_is_asked_on_its_query_port_first() {
    let (egg, mut server) = server("Enshrouded", 15636, &[]);
    server.variables.push(ServerVariable { env: "QUERY_PORT".into(), value: "15637".into() });
    assert_eq!(probe(&egg, &server).ports, [15637, 15636]);
}

#[test]
fn a_query_with_a_password_names_it_and_waits_until_it_is_set() {
    let ark = "ARK: Survival Ascended";
    for (name, changed, expected) in [
        ("Palworld", &[("ADMIN_PASSWORD", "x")][..], Ok((8212, "ADMIN_PASSWORD"))),
        ("Palworld", &[], Err(CountGap::Password)),
        ("Palworld", &[("ADMIN_PASSWORD", "x"), ("REST_API_ENABLED", "False")], Err(CountGap::Api)),
        (ark, &[("ARK_ADMIN_PASSWORD", "x")], Ok((37015, "ARK_ADMIN_PASSWORD"))),
        (ark, &[], Err(CountGap::Password)),
        ("Teamspeak3 Server", &[("SERVERADMIN_PASSWORD", "x")], Ok((10011, "SERVERADMIN_PASSWORD"))),
        ("Teamspeak3 Server", &[], Err(CountGap::Password)),
        ("Teamspeak3 Server", &[("QUERY_PROTOCOLS_VAR", "ssh,http")], Err(CountGap::QueryProtocol)),
        ("tModloader", &[("LANGUAGE", "2")], Err(CountGap::Language)),
    ] {
        let (egg, server) = server(name, 7000, changed);
        let found = resolve(&egg, &server).map(|probe| (probe.ports[0], probe.secret));
        assert_eq!(found, expected, "{name} {changed:?}");
        // The port the password guards stays inside the container.
        assert!(server.extra_ports().into_iter().all(|port| found.is_err() || u32::from(port) != expected.unwrap().0));
    }
}

#[test]
fn a_new_teamspeak_server_gets_a_password_unless_it_has_one() {
    let (egg, server) = server("Teamspeak3 Server", 9987, &[]);
    let mut variables = server.variables;
    let password = |variables: &[ServerVariable]| {
        variables.iter().find(|variable| variable.env == TEAMSPEAK_PASSWORD).map(|variable| variable.value.clone())
    };
    fill_password(&egg, &mut variables);
    let first = password(&variables);
    assert_eq!(first.as_ref().map(String::len), Some(32));
    fill_password(&egg, &mut variables);
    assert_eq!(password(&variables), first);
}

#[test]
fn a_palworld_server_from_before_the_api_setting_is_told_to_turn_it_on() {
    let (egg, mut server) = server("Palworld", 8211, &[("ADMIN_PASSWORD", "x")]);
    server.variables.retain(|variable| !variable.env.starts_with("REST_API"));
    assert_eq!(count_gap(&egg, &server, &[PlayerQuery::Palworld]), CountGap::Api);
}

#[test]
fn a_missing_count_is_explained() {
    let old = [PlayerQuery::MinecraftSlp];
    let new = [PlayerQuery::MinecraftSlp, PlayerQuery::A2s, PlayerQuery::Satisfactory];
    let gap = |name, agent: &[PlayerQuery]| {
        let (egg, server) = server(name, 7000, &[]);
        count_gap(&egg, &server, agent)
    };
    assert_eq!(gap("Rust", &old), CountGap::OldAgent);
    assert_eq!(gap("Rust", &new), CountGap::NoAnswer);
    assert_eq!(gap("Paper", &old), CountGap::NoAnswer);
    assert_eq!(gap("Valheim", &new), CountGap::Crossplay);
    let (egg, server) = server("Rust", 7000, &[("QUERY_PORT", "none")]);
    assert_eq!(count_gap(&egg, &server, &new), CountGap::QueryPort);
    assert_eq!(gap("Satisfactory", &new), CountGap::Token);
    assert_eq!(gap("Velocity", &new), CountGap::Unsupported);
}
