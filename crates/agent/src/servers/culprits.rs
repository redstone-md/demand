//! Which mods broke a start, by what Forge, NeoForge and Fabric say before they give up.

use std::collections::BTreeSet;

/// Reasons a mod may fail for though nothing is wrong with it.
const NOT_THE_MOD: [&str; 4] = [
    "OutOfMemoryError",
    "insufficient memory for the Java Runtime",
    "No space left on device",
    "UnsupportedClassVersionError",
];
/// The mod's id follows.
const BEFORE: [&str; 3] =
    ["Failed to create mod instance. ModID: ", "due to errors, provided by '", "Mixin apply for mod "];
/// The mod's id stands before it, in brackets.
const AFTER: [&str; 2] = [") has failed to load correctly", ") encountered an error during the "];

/// The ids of the mods the loader names; none when the failure has another reason.
pub fn named(lines: &[String]) -> BTreeSet<String> {
    if lines.iter().any(|line| NOT_THE_MOD.iter().any(|sign| line.contains(sign))) {
        return BTreeSet::new();
    }
    lines.iter().filter_map(|line| culprit(line)).collect()
}

fn culprit(line: &str) -> Option<String> {
    let follows = BEFORE.iter().find_map(|sign| {
        let rest = &line[line.find(sign)? + sign.len()..];
        Some(&rest[..rest.find(|c| !in_id(c)).unwrap_or(rest.len())])
    });
    let precedes = || {
        AFTER.iter().find_map(|sign| {
            let head = &line[..line.find(sign)?];
            Some(&head[head.rfind('(')? + 1..])
        })
    };
    let id = follows.or_else(precedes)?;
    (!id.is_empty() && id.chars().all(in_id)).then(|| id.to_owned())
}

fn in_id(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.')
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(lines: &[&str]) -> Vec<String> {
        named(&lines.iter().map(|line| (*line).to_owned()).collect::<Vec<_>>()).into_iter().collect()
    }

    /// Printed by Forge 47.4.28, NeoForge 21.1.80 and Fabric Loader 0.16.9.
    #[test]
    fn the_loaders_name_the_mod_that_broke_the_start() {
        let forge = [
            "[main/INFO]: Found mod file fine.jar of type MOD",
            "[modloading-worker-0/ERROR] [ne.mi.fm.ja.FMLModContainer/LOADING]: Failed to create mod instance. ModID: hudmod, class ex.hud.Hud",
            "java.lang.RuntimeException: Attempted to load class net/minecraft/client/Minecraft for invalid dist DEDICATED_SERVER",
            "\tFailure message: Badmod Name (badmod) has failed to load correctly",
        ];
        assert_eq!(read(&forge), ["badmod", "hudmod"]);
        let fabric = [
            "java.lang.RuntimeException: Could not execute entrypoint stage 'main' due to errors, provided by 'hudmod' at 'ex.hud.Hud'!",
            "Caused by: java.lang.ClassNotFoundException: net.minecraft.class_310",
        ];
        assert_eq!(read(&fabric), ["hudmod"]);
    }

    #[test]
    fn a_full_disk_or_memory_is_not_the_mods_fault() {
        let line = "Big Mod (bigmod) has failed to load correctly";
        assert_eq!(read(&[line]), ["bigmod"]);
        assert!(read(&[line, "java.lang.OutOfMemoryError: Java heap space"]).is_empty());
    }
}
