//! Which mods run only in the player's game, by what their jars say about themselves. CurseForge's packs do
//! not tell, and such a mod can stop a server from starting.

use std::collections::HashSet;
use std::io::{Read, Seek};

use serde_json::Value;
use zip::ZipArchive;

const MAX_METADATA: u64 = 1 << 20;
const FORGE_FILES: [&str; 2] = ["META-INF/neoforge.mods.toml", "META-INF/mods.toml"];
/// Parts of the platform, which are always there.
const PLATFORM: [&str; 3] = ["minecraft", "forge", "neoforge"];

/// What one jar says: its mods, whether it is only for the client, and which mods it cannot run without.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Mod {
    pub ids: Vec<String>,
    pub client_only: bool,
    pub needs: Vec<String>,
}

/// Reads a jar's metadata; `None` for a jar without any, which is kept.
pub fn read(jar: impl Read + Seek) -> Option<Mod> {
    let mut jar = ZipArchive::new(jar).ok()?;
    let mut text = |name: &str| {
        let mut text = String::new();
        jar.by_name(name).ok()?.take(MAX_METADATA).read_to_string(&mut text).ok()?;
        Some(text)
    };
    // A jar for both loaders is judged by the first that is there; they agree in practice.
    if let Some(fabric) = text("fabric.mod.json") {
        return fabric_mod(&serde_json::from_str(&fabric).ok()?);
    }
    FORGE_FILES.iter().find_map(|name| text(name)).and_then(|toml| forge_mod(&toml.parse().ok()?))
}

fn fabric_mod(json: &Value) -> Option<Mod> {
    let mut ids = vec![json["id"].as_str()?.to_owned()];
    ids.extend(json["provides"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
    let needs = json["depends"].as_object().map(|depends| depends.keys().cloned().collect()).unwrap_or_default();
    Some(Mod { ids, client_only: json["environment"].as_str() == Some("client"), needs })
}

fn forge_mod(toml: &toml::Table) -> Option<Mod> {
    let list = |value: Option<&toml::Value>| value.and_then(toml::Value::as_array).cloned().unwrap_or_default();
    let text =
        |value: &toml::Value, key: &str| value.get(key).and_then(toml::Value::as_str).unwrap_or_default().to_owned();
    let ids: Vec<String> = list(toml.get("mods")).iter().map(|entry| text(entry, "modId")).collect();
    let client_only = toml.get("clientSideOnly").and_then(toml::Value::as_bool).unwrap_or_default();
    let mut needs = Vec::new();
    let tables = toml.get("dependencies").and_then(toml::Value::as_table);
    for dependency in ids.iter().filter_map(|id| tables?.get(id)).flat_map(|entries| list(Some(entries))) {
        let id = text(&dependency, "modId");
        let client = text(&dependency, "side").eq_ignore_ascii_case("client");
        let required = dependency.get("mandatory").and_then(toml::Value::as_bool).unwrap_or_default()
            || text(&dependency, "type").eq_ignore_ascii_case("required");
        // The side says only where the version is checked: mods with blocks of their own have "CLIENT" at Minecraft.
        if required && !client && !PLATFORM.contains(&id.as_str()) {
            needs.push(id);
        }
    }
    (!ids.is_empty()).then_some(Mod { ids, client_only, needs })
}

/// Which of `mods` a server does without: the client ones no other mod of the server needs.
pub fn client_only(mods: &[(String, Mod)]) -> Vec<String> {
    let mut left_out: HashSet<&str> =
        mods.iter().filter(|(_, info)| info.client_only).map(|(path, _)| path.as_str()).collect();
    loop {
        let needed: HashSet<&String> = mods
            .iter()
            .filter(|(path, _)| !left_out.contains(path.as_str()))
            .flat_map(|(_, info)| &info.needs)
            .collect();
        let wanted = |info: &Mod| info.ids.iter().any(|id| needed.contains(id));
        let back: Vec<&str> = mods
            .iter()
            .filter(|(path, info)| left_out.contains(path.as_str()) && wanted(info))
            .map(|(path, _)| path.as_str())
            .collect();
        if back.is_empty() {
            let mut list: Vec<String> = left_out.into_iter().map(str::to_owned).collect();
            list.sort();
            return list;
        }
        for path in back {
            left_out.remove(path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn forge(id: &str, extra: &str, side: &str) -> Mod {
        let toml = format!(
            "{extra}\n[[mods]]\nmodId=\"{id}\"\n[[dependencies.{id}]]\nmodId=\"minecraft\"\nmandatory=true\nside=\"{side}\"\n\
             [[dependencies.{id}]]\nmodId=\"lib\"\nmandatory=true\nside=\"BOTH\"\n"
        );
        forge_mod(&toml.parse().unwrap()).unwrap()
    }

    #[test]
    fn client_mods_are_left_out_unless_the_server_needs_them() {
        assert!(forge("hud", "clientSideOnly=true", "BOTH").client_only);
        assert!(!forge("supplementaries", "", "CLIENT").client_only);
        let jei = forge("jei", "", "BOTH");
        assert!(!jei.client_only);
        assert_eq!(jei.needs, ["lib"]);
        let hud = fabric_mod(&serde_json::json!({ "id": "hud", "environment": "client" })).unwrap();
        let lib = fabric_mod(&serde_json::json!({ "id": "lib", "environment": "client" })).unwrap();
        let mods = [("mods/jei.jar".to_owned(), jei), ("mods/hud.jar".into(), hud), ("mods/lib.jar".into(), lib)];
        assert_eq!(client_only(&mods), ["mods/hud.jar"]);
    }
}
