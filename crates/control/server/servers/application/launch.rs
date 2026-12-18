//! The spec an agent runs a server from: the egg resolved with the server's settings, as Wings would.

use std::collections::{BTreeMap, HashMap};

use demand_eggs::placeholders::{Context, render};
use demand_eggs::{Egg, Parser, Stop, StopSignal};
use demand_protocol::v1::{FilePatch, Installer, PlayerQuery, ServerSpec};
use serde_json::Value;

use super::java_properties;
use crate::servers::domain::Server;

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
    let context =
        Context { env: env.clone(), ip: BIND_IP.into(), port: server.port, memory: u64::from(server.memory_mb) };
    let startup = egg.startup.first().map(|command| render(&command.command, &context)).unwrap_or_default();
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
            script: install.script.clone(),
        }),
        files: egg
            .files
            .iter()
            .map(|file| FilePatch {
                path: file.path.clone(),
                parser: parser(file.parser).into(),
                values: file.find.iter().map(|(key, value)| (key.clone(), text(value, &context))).collect(),
            })
            .collect(),
        players: players(egg).into(),
    }
}

/// How the agent counts players. Eggs without a known query send no counts, so they never stop when empty.
fn players(egg: &Egg) -> PlayerQuery {
    if java_properties(egg).is_some() { PlayerQuery::MinecraftSlp } else { PlayerQuery::Unspecified }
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

/// A patch value with its placeholders filled; structured values travel as JSON text.
fn text(value: &Value, context: &Context) -> String {
    match value {
        Value::String(text) => render(text, context),
        other => render(&other.to_string(), context),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::servers::domain::{ServerState, ServerVariable};

    const EGG: &str = r#"{"meta":{"version":"PTDL_v2"},"name":"Paper","author":"a@b.c",
        "startup":"java -Xmx{{SERVER_MEMORY}}M -jar {{SERVER_JARFILE}}",
        "docker_images":{"Java 21":"ghcr.io/pterodactyl/yolks:java_21"},
        "config":{"stop":"stop","startup":"{\"done\":\")! For help, type \"}",
            "files":"{\"server.properties\":{\"parser\":\"properties\",\"find\":{\"server-port\":\"{{server.build.default.port}}\"}}}"},
        "scripts":{"installation":{"container":"ghcr.io/pterodactyl/installers:alpine","entrypoint":"ash","script":"echo hi"}},
        "variables":[{"name":"Jar","env_variable":"SERVER_JARFILE","default_value":"server.jar"}]}"#;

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
            port: 25570,
            idle_after: 10,
            idle_policy: None,
            restore_pending: false,
            variables: vec![ServerVariable { env: "SERVER_JARFILE".into(), value: "paper.jar".into() }],
            state: ServerState::Archived,
            created_at: 0,
            updated_at: 0,
        };
        let spec = spec(&server, &egg);
        assert_eq!(spec.startup, "java -Xmx2048M -jar paper.jar");
        assert_eq!(spec.files[0].values["server-port"], "25570");
        assert_eq!(spec.env["SERVER_PORT"], "25570");
        assert_eq!(spec.stop, "stop");
        assert_eq!(spec.players(), PlayerQuery::MinecraftSlp);
        assert_eq!(spec.installer.unwrap().entrypoint, "ash");
    }
}
