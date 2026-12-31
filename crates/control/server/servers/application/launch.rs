//! The spec an agent runs a server from: the egg resolved with the server's settings, as Wings would.

use std::collections::{BTreeMap, HashMap};

use demand_eggs::placeholders::{Context, render, variables};
use demand_eggs::{Egg, Parser, Stop, StopSignal, Variable};
use demand_protocol::v1::{FilePatch, Installer, ServerSpec};
use serde_json::Value;

use super::players::probe;
use crate::servers::domain::Server;

const EULA_MISSING: &str = "Accept the Minecraft EULA (https://aka.ms/MinecraftEULA) in the server's settings first.";

/// Refuses to start a server whose egg needs the Minecraft EULA before the owner accepted it.
pub fn check_eula(server: &Server, egg: &Egg) -> voltrs::Result<()> {
    if needs_eula(egg) && !server.eula_accepted {
        return Err(voltrs::Error::bad_request(EULA_MISSING));
    }
    Ok(())
}

/// Whether the egg's game asks for the Minecraft EULA before it starts.
pub fn needs_eula(egg: &Egg) -> bool {
    egg.features.iter().any(|feature| feature == "eula")
}

/// The address games bind to inside their container; the port is published on every address of the machine.
const BIND_IP: &str = "0.0.0.0";

/// Everything the agent needs to install and start `server`.
pub fn spec(server: &Server, egg: &Egg) -> ServerSpec {
    let mut env: BTreeMap<String, String> =
        server.variables.iter().map(|variable| (variable.env.clone(), variable.value.clone())).collect();
    env.insert("SERVER_MEMORY".into(), server.memory_mb.to_string());
    env.insert("SERVER_IP".into(), BIND_IP.into());
    env.insert("SERVER_PORT".into(), server.port.to_string());
    env.insert("P_SERVER_UUID".into(), server.id.clone());
    env.insert("P_SERVER_LOCATION".into(), "demand".into());
    env.insert("TZ".into(), "UTC".into());
    // Variables that joined the egg after the server was made. Their defaults fill the start command and reach the
    // installer, but stay out of the environment and config files: the owner may have set the same by hand.
    let added: Vec<_> = egg.variables.iter().filter(|variable| !env.contains_key(&variable.env)).collect();
    let mut filled = env.clone();
    filled.extend(added.iter().map(|variable| (variable.env.clone(), variable.default.clone())));
    let context = Context { env: filled, ip: BIND_IP.into(), port: server.port, memory: u64::from(server.memory_mb) };
    let startup = egg.startup.first().map(|command| render(&command.command, &context)).unwrap_or_default();
    let players = probe(egg, server);
    ServerSpec {
        id: server.id.clone(),
        image: server.image.clone(),
        startup,
        env: env.into_iter().collect::<HashMap<_, _>>(),
        memory_mb: server.memory_mb,
        port: u32::from(server.port),
        stop: stop(&egg.stop),
        done: egg.done.clone(),
        installer: egg.install.as_ref().map(|install| Installer {
            image: install.image.clone(),
            entrypoint: install.entrypoint.clone(),
            script: with_defaults(&install.script, &added),
        }),
        files: egg
            .files
            .iter()
            .map(|file| FilePatch {
                path: file.path.clone(),
                parser: parser(file.parser).into(),
                // Objects replace by pattern, which only a proxy's egg uses, for addresses this panel does not have.
                values: file
                    .find
                    .iter()
                    .filter(|(_, value)| !value.is_object() && !names(value, &added))
                    .map(|(key, value)| (key.clone(), text(value, &context)))
                    .collect(),
            })
            .chain(eula(server, egg))
            .collect(),
        players: players.query.into(),
        query_ports: players.ports,
        query_secret: players.secret.into(),
        extra_ports: server.extra_ports().into_iter().map(u32::from).collect(),
        pack: None,
        epoch: 0,
        fronted_ports: Vec::new(),
        java_agent: None,
        steam_through_bridge: false,
    }
}

/// `eula=true` in `eula.txt`, written before every start once the owner accepted it.
fn eula(server: &Server, egg: &Egg) -> Option<FilePatch> {
    (needs_eula(egg) && server.eula_accepted).then(|| FilePatch {
        path: "eula.txt".into(),
        parser: "properties".into(),
        values: HashMap::from([("eula".to_owned(), "true".to_owned())]),
    })
}

/// The stop as the agent reads it: a console command, or `^` and a signal name.
fn stop(stop: &Stop) -> String {
    match stop {
        Stop::Command(command) => command.clone(),
        Stop::Signal(StopSignal::Interrupt) => "^SIGINT".into(),
        Stop::Signal(StopSignal::Terminate) => "^SIGTERM".into(),
        Stop::Signal(StopSignal::Abort) => "^SIGABRT".into(),
        Stop::Signal(StopSignal::Kill) => "^SIGKILL".into(),
    }
}

fn parser(parser: Parser) -> &'static str {
    match parser {
        Parser::Properties => "properties",
        Parser::Yaml => "yaml",
        Parser::Json => "json",
        Parser::Ini => "ini",
        Parser::Xml => "xml",
        Parser::File => "file",
    }
}

/// Whether a config patch takes its value from one of `added`.
fn names(value: &Value, added: &[&Variable]) -> bool {
    value.as_str().is_some_and(|text| variables(text).any(|env| added.iter().any(|variable| variable.env == env)))
}

/// An install script that finds the defaults of `added` in its environment.
fn with_defaults(script: &str, added: &[&Variable]) -> String {
    let set = |variable: &&Variable| format!("export {}='{}'\n", variable.env, variable.default.replace('\'', r"'\''"));
    added.iter().map(set).chain([script.to_owned()]).collect()
}

/// A patch value with its placeholders filled; structured values travel as JSON text.
fn text(value: &Value, context: &Context) -> String {
    match value {
        Value::String(text) => render(text, context),
        other => render(&other.to_string(), context),
    }
}

#[cfg(test)]
mod tests {
    use demand_protocol::v1::PlayerQuery;

    use super::*;
    use crate::servers::domain::{ServerState, ServerVariable};

    const EGG: &str = r#"{"meta":{"version":"PTDL_v2"},"name":"Paper","author":"a@b.c",
        "startup":"java -Xmx{{SERVER_MEMORY}}M -jar {{SERVER_JARFILE}} {{FLAGS}}",
        "docker_images":{"Java 21":"ghcr.io/pterodactyl/yolks:java_21"},
        "config":{"stop":"stop","startup":"{\"done\":\")! For help, type \"}",
            "files":"{\"server.properties\":{\"parser\":\"properties\",\"find\":{\"server-port\":\"{{server.build.default.port}}\",\"flags\":\"{{env.FLAGS}}\"}}}"},
        "scripts":{"installation":{"container":"ghcr.io/pterodactyl/installers:alpine","entrypoint":"ash","script":"echo hi"}},
        "variables":[{"name":"Jar","env_variable":"SERVER_JARFILE","default_value":"server.jar"},
            {"name":"Added later","env_variable":"FLAGS","default_value":"nogui"}]}"#;

    #[test]
    fn the_spec_fills_the_start_command_and_config_patches() {
        let egg = Egg::parse(EGG).unwrap();
        let server = Server {
            id: "s1".into(),
            owner_id: "u1".into(),
            name: "Paper".into(),
            egg_id: egg.id.to_string(),
            egg_name: egg.name.clone(),
            image: egg.images[0].reference.clone(),
            memory_mb: 2048,
            machine_id: Some("m1".into()),
            auto_placed: false,
            auto_spot: false,
            auto_cloud: false,
            port: 25570,
            idle_after: 10,
            idle_policy: None,
            restore_pending: false,
            eula_accepted: false,
            auto_restart: false,
            own_ports: Vec::new(),
            variables: vec![ServerVariable { env: "SERVER_JARFILE".into(), value: "paper.jar".into() }],
            state: ServerState::Archived,
            created_at: 0,
            updated_at: 0,
        };
        let spec = spec(&server, &egg);
        assert_eq!(spec.startup, "java -Xmx2048M -jar paper.jar nogui");
        assert_eq!(spec.files[0].values["server-port"], "25570");
        assert!(!spec.files[0].values.contains_key("flags"), "the owner may have set it by hand");
        assert!(!spec.env.contains_key("FLAGS"));
        assert_eq!(spec.installer.as_ref().unwrap().script, "export FLAGS='nogui'\necho hi");
        assert_eq!(spec.env["SERVER_PORT"], "25570");
        assert_eq!(spec.stop, "stop");
        assert_eq!(spec.players(), PlayerQuery::MinecraftSlp);
        assert_eq!(spec.installer.unwrap().entrypoint, "ash");
    }
}
