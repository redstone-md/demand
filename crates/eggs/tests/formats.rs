//! Each supported format read from a real egg.

use demand_eggs::{Egg, Format, Parser, Stop, StopSignal, identity};
use uuid::Uuid;

fn fixture(name: &str) -> Egg {
    let path = format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    Egg::parse(&std::fs::read_to_string(path).unwrap()).unwrap()
}

#[test]
fn pelican_v3_yaml_keeps_named_commands_image_order_and_config_maps() {
    let paper = fixture("egg-paper.yaml");
    assert_eq!(paper.format, Format::PlcnV3);
    assert_eq!(paper.id, Uuid::parse_str("5da37ef6-58da-4169-90a6-e683e1721247").unwrap());
    assert_eq!(paper.images[0].label, "Java 25");
    assert_eq!(paper.startup[0].label, "Default");
    assert!(paper.startup[0].command.contains("{{SERVER_JARFILE}}"));
    let properties = &paper.files[0];
    assert_eq!((properties.path.as_str(), properties.parser), ("server.properties", Parser::Properties));
    assert_eq!(properties.find["server-port"], "{{server.allocations.default.port}}");
    assert_eq!(paper.done, [")! For help, type "]);
    assert_eq!(paper.stop, Stop::Command("stop".to_owned()));
    assert!(paper.install.unwrap().script.starts_with("#!/bin/ash"));
}

#[test]
fn pterodactyl_json_reads_embedded_config_signal_stop_and_rule_strings() {
    let ts3 = fixture("egg-pterodactyl-teamspeak3.json");
    assert_eq!(ts3.format, Format::PtdlV2);
    assert_eq!(ts3.stop, Stop::Signal(StopSignal::Interrupt));
    assert!(ts3.files.is_empty());
    assert_eq!(ts3.done, ["listening on 0.0.0.0:"]);
    let query = ts3.variables.iter().find(|variable| variable.env == "QUERY_PORT").unwrap();
    assert_eq!(query.rules, ["required", "integer", "between:1025,65535"]);
}

#[test]
fn eggs_without_uuid_get_a_stable_one_from_their_source() {
    let spigot = fixture("egg-pterodactyl-spigot.json");
    let url = spigot.update_url.as_deref().unwrap();
    assert_eq!(spigot.id, Uuid::new_v5(&Uuid::NAMESPACE_URL, url.as_bytes()));

    let ts3 = fixture("egg-pterodactyl-teamspeak3.json");
    assert_eq!(ts3.update_url, None);
    assert_eq!(ts3.id, identity::resolve(None, None, &ts3.name, &ts3.author));
    assert_eq!(ts3.id, fixture("egg-pterodactyl-teamspeak3.json").id);
}

#[test]
fn the_first_pterodactyl_format_lists_its_images() {
    for images in [r#""images":["a:1","b:2"]"#, r#""image":"a:1""#] {
        let source = format!(
            r#"{{"meta":{{"version":"PTDL_v1"}},"name":"Old","startup":"run","config":{{"stop":"quit"}},{images}}}"#
        );
        let egg = Egg::parse(&source).expect("parses");
        assert_eq!(egg.images[0].reference, "a:1");
    }
}

#[test]
fn unknown_formats_are_refused() {
    let error = Egg::parse(r#"{"meta":{"version":"PTDL_v9"},"name":"Old"}"#).unwrap_err();
    assert_eq!(error.to_string(), r#"unsupported egg format "PTDL_v9""#);
}

#[test]
fn blank_or_empty_named_commands_fall_back_to_a_runnable_default() {
    let egg = |commands: &str| {
        Egg::parse(&format!(
            r#"{{"meta":{{"version":"PLCN_v3"}},"name":"Test","startup":"./run","startup_commands":{commands},"config":{{"stop":"stop"}}}}"#
        ))
        .unwrap()
    };
    assert_eq!(egg("{}").startup[0].command, "./run");
    let named = egg(r#"{"Broken":" ","Fast":"./fast"}"#);
    assert_eq!((named.startup.len(), named.startup[0].label.as_str()), (1, "Fast"));
}

#[test]
fn a_yaml_flow_mapping_is_read_as_yaml() {
    let egg = Egg::parse("{meta: {version: PTDL_v2}, name: Flow, startup: ./run, config: {stop: stop}}").unwrap();
    assert_eq!(egg.name, "Flow");
}

#[test]
fn an_image_for_arm_machines_is_not_one_to_choose() {
    let source = r#"{"meta":{"version":"PTDL_v2"},"name":"Factorio","author":"a@b.c","startup":"./run",
        "docker_images":{"ARM":"ghcr.io/x/yolks:box64","Debian":"ghcr.io/x/yolks:debian"},"config":{"stop":"^C"}}"#;
    let egg = Egg::parse(source).unwrap();
    assert_eq!((egg.images.len(), egg.images[0].label.as_str()), (1, "Debian"));
    assert_eq!(egg.arm_image.as_deref(), Some("ghcr.io/x/yolks:box64"));
}
