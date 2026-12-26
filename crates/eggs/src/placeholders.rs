//! `{{...}}` placeholders in start commands and config patches, resolved as Wings and the panel do.

use std::collections::BTreeMap;

/// Values a server is started with.
#[derive(Debug, Clone, Default)]
pub struct Context {
    /// Egg variables and the `SERVER_*` environment, by name.
    pub env: BTreeMap<String, String>,
    /// Address the game binds to.
    pub ip: String,
    /// Primary port.
    pub port: u16,
    /// Memory limit in MiB.
    pub memory: u64,
}

impl Context {
    fn resolve(&self, key: &str) -> Option<String> {
        match key {
            "server.build.default.port" | "server.allocations.default.port" | "SERVER_PORT" => {
                Some(self.port.to_string())
            }
            "server.build.default.ip" | "server.allocations.default.ip" | "SERVER_IP" => Some(self.ip.clone()),
            "server.build.memory" | "SERVER_MEMORY" => Some(self.memory.to_string()),
            _ => self.env.get(variable(key)).cloned(),
        }
    }
}

/// The variable a placeholder's `key` names, in every spelling eggs use.
fn variable(key: &str) -> &str {
    ["server.build.env.", "server.environment.", "env."]
        .iter()
        .find_map(|prefix| key.strip_prefix(prefix))
        .unwrap_or(key)
}

/// The variables `template` takes values from.
pub fn variables(template: &str) -> impl Iterator<Item = &str> {
    let keys = template.split("{{").skip(1).filter_map(|rest| rest.split_once("}}"));
    keys.map(|(key, _)| variable(key.trim()))
}

/// Replaces every `{{key}}` the context knows; unknown placeholders stay as written, as in Wings.
pub fn render(template: &str, context: &Context) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(start) = rest.find("{{") {
        let Some(length) = rest[start + 2..].find("}}") else { break };
        let end = start + 2 + length;
        out.push_str(&rest[..start]);
        match context.resolve(rest[start + 2..end].trim()) {
            Some(value) => out.push_str(&value),
            None => out.push_str(&rest[start..end + 2]),
        }
        rest = &rest[end + 2..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fills_known_placeholders_and_keeps_unknown_ones() {
        let context = Context {
            env: BTreeMap::from([("SERVER_JARFILE".to_owned(), "server.jar".to_owned())]),
            ip: "0.0.0.0".to_owned(),
            port: 25565,
            memory: 2048,
        };
        let rendered = render(
            "java -Xmx{{SERVER_MEMORY}}M -jar {{ SERVER_JARFILE }} {{server.environment.SERVER_JARFILE}} --port {{server.allocations.default.port}} {{config.docker.interface}}",
            &context,
        );
        assert_eq!(rendered, "java -Xmx2048M -jar server.jar server.jar --port 25565 {{config.docker.interface}}");
    }
}
