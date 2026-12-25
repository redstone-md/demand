//! Which SRV records a game uses, so players can type a name without a port.

use demand_eggs::Egg;

use crate::servers::application::{PlayerSource, java_properties, player_source};

/// The tag prefix with which an egg names its own SRV services, such as `srv:_ts3._udp`.
const SRV_TAG: &str = "srv:";
const MINECRAFT_JAVA: &str = "_minecraft._tcp";
const TEAMSPEAK: &str = "_ts3._udp";
/// Part of the start commands of TeamSpeak 6, which Demand cannot count the people of.
const TEAMSPEAK_6: &str = "tsserver";

/// The SRV services of the egg's game: those its `srv:` tags name, `_minecraft._tcp` for Minecraft Java
/// servers and proxies, or `_ts3._udp` for TeamSpeak. Other games get A or AAAA records only. Bedrock clients do not look up SRV.
pub fn srv_services(egg: &Egg) -> Vec<String> {
    let mut tagged: Vec<String> = Vec::new();
    let services = egg.tags.iter().filter_map(|tag| tag.strip_prefix(SRV_TAG));
    for service in services.map(|service| service.trim().to_ascii_lowercase()) {
        // Tags differing only in case name one service; a repeat would create its record twice.
        if valid_service(&service) && !tagged.contains(&service) {
            tagged.push(service);
        }
    }
    if !tagged.is_empty() {
        return tagged;
    }
    if player_source(egg) == Some(PlayerSource::Teamspeak)
        || egg.startup.iter().any(|start| start.command.contains(TEAMSPEAK_6))
    {
        return vec![TEAMSPEAK.to_owned()];
    }
    let java_features = egg.features.iter().any(|feature| matches!(feature.as_str(), "eula" | "java_version"));
    let proxy = java_features && egg.tags.iter().any(|tag| tag.eq_ignore_ascii_case("minecraft"));
    if java_properties(egg).is_some() || proxy { vec![MINECRAFT_JAVA.to_owned()] } else { Vec::new() }
}

/// `_service._tcp` or `_service._udp`.
fn valid_service(service: &str) -> bool {
    let Some((name, protocol)) = service.split_once('.') else { return false };
    let label = name.strip_prefix('_').unwrap_or_default();
    matches!(protocol, "_tcp" | "_udp")
        && !label.is_empty()
        && label.len() <= 15
        && label.chars().all(|char| char.is_ascii_lowercase() || char.is_ascii_digit() || char == '-')
}
