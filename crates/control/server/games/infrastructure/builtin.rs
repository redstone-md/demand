//! Eggs that ship with Demand, from the MIT-licensed pterodactyl/panel and pelican-eggs repositories;
//! `eggs/NOTICE.md` lists where each one comes from. `eggs/settings/` explains the settings of each.

use std::collections::HashMap;
use std::sync::LazyLock;

use demand_eggs::Egg;

use crate::games::domain::GameGuide;

/// Declares every built-in egg with its guide, so neither can be missing.
macro_rules! builtin {
    ($($game:literal)*) => {
        /// The source text of every built-in egg.
        pub const BUILTIN_EGGS: &[&str] = &[$(include_str!(concat!("../../../eggs/", $game, ".json"))),*];
        const GUIDES: &[&str] = &[$(include_str!(concat!("../../../eggs/settings/", $game, ".yaml"))),*];
    };
}

builtin! {
    "7-days-to-die" "abiotic-factor" "alchemy-factory" "alien-swarm-reactive-drop" "american-truck-simulator"
    "among-us-impostor" "archean" "ark-survival-ascended" "ark-survival-evolved" "arma-3" "arma-reforger"
    "armagetron-advanced" "aska" "assaultcube" "assetto-corsa" "assetto-corsa-freeroam" "astro-colony" "astroneer"
    "automobilista-2" "avorion" "barotrauma" "beammp" "black-mesa" "brainbread-2" "brickadia" "bzflag" "classicube"
    "clone-hero" "codename-cure" "colony-survival" "conan-exiles" "conan-exiles-enhanced" "contagion" "core-keeper"
    "counter-strike-1-6" "counter-strike-2" "counter-strike-condition-zero" "counter-strike-source" "craftopia"
    "cryofall" "cs2d" "cubic-odyssey" "custom-hlds-engine-game" "custom-rehlds-engine-game"
    "custom-source-engine-game" "day-of-defeat" "day-of-defeat-source" "day-of-dragons" "day-of-infamy" "dayz"
    "ddracenetwork" "deadpoly" "desynced" "dont-starve-together" "double-action-boogaloo" "echoes-of-elysium" "eco"
    "empires-mod" "empyrion-galactic-survival" "enshrouded" "et-legacy" "euro-truck-simulator-2" "exfil" "factorio"
    "fistful-of-frags" "fivem" "foundry" "foundry-vtt" "freeciv" "frozen-flame" "garrys-mod" "ground-branch"
    "gta-connected" "half-life-2-deathmatch" "half-life-deathmatch" "half-life-deathmatch-source"
    "half-life-opposing-force" "holdfast" "humanitz" "hurtworld" "hypersomnia" "hytale" "icarus" "insurgency"
    "insurgency-sandstorm" "iosoccer" "jamulus" "just-cause-3-multiplayer" "kerbal-space-program-dmp"
    "kerbal-space-program-lmp" "killing-floor-2" "kissmp" "left-4-dead" "left-4-dead-2" "longvinter" "megamek"
    "midnight-ghost-hunt" "military-conflict-vietnam" "mindustry" "minecraft-arclight"
    "minecraft-attack-of-the-b-team" "minecraft-bedrock" "minecraft-blightfall" "minecraft-bungeecord"
    "minecraft-canvas" "minecraft-cuberite" "minecraft-curseforge-generic" "minecraft-endstone" "minecraft-fabric"
    "minecraft-folia" "minecraft-forge" "minecraft-ftb" "minecraft-ketting" "minecraft-levilamina" "minecraft-limbo"
    "minecraft-modrinth-generic" "minecraft-mohist" "minecraft-nanolimbo" "minecraft-neoforge" "minecraft-paper"
    "minecraft-pocketmine" "minecraft-powernukkitx" "minecraft-purpur" "minecraft-purpur-geyser" "minecraft-quilt"
    "minecraft-spigot" "minecraft-sponge" "minecraft-technic" "minecraft-tekkit" "minecraft-tekkit-2"
    "minecraft-tekkit-classic" "minecraft-tekkit-legends" "minecraft-tekkit-smp" "minecraft-the-1-12-2-pack"
    "minecraft-the-1-7-10-pack" "minecraft-vanilla" "minecraft-velocity" "minecraft-viaproxy" "minecraft-waterdogpe"
    "minecraft-youer" "minetest" "mordhau" "multi-theft-auto" "mumble" "myth-of-empires" "natural-selection-2"
    "nazi-zombies-portable" "nebulous-fleet-command" "necesse" "neverwinter-nights-enhanced-edition"
    "night-of-the-dead" "nightingale" "no-more-room-in-hell" "no-one-survived" "nova-life-amboise" "nuclear-option"
    "one-hour-one-life" "openarena" "openmp" "openra" "openra-dune2000" "openra-tiberian-dawn" "openrct2" "openttd"
    "operation-harsh-doorstop" "palworld" "path-of-titans" "pavlov-vr" "pirates-vikings-and-knights-ii" "pixark"
    "plains-of-pain" "post-scriptum" "project-zomboid" "puck" "qanga" "quake-live" "red-eclipse" "redm" "renown"
    "resonite" "rimworld-together" "rising-world" "risk-of-rain-2" "romestead" "runescape-dragonwilds" "rust"
    "sapiens" "satisfactory" "sauerbraten" "scp-5k" "scp-secret-laboratory" "scp-secret-laboratory-exiled" "scum"
    "ships-at-sea" "single-player-tarkov" "skyrim-together" "smalland-survive-the-wilds" "solace-crafting" "soldat"
    "soldat-2" "sonic-robo-blast-2" "sons-of-the-forest" "soulmask" "sourcecoop" "space-engineers"
    "space-engineers-torch" "space-station-14" "squad" "starbound" "starmade" "starrupture" "stationeers"
    "stationeers-bepinex" "stormforge" "stormworks-build-and-rescue" "subnautica" "subsistence" "sunkenland"
    "supertuxkart" "survive-the-nights" "sven-co-op" "swords-n-magic-and-stuff" "team-fortress-2"
    "team-fortress-classic" "teamspeak-6" "teamspeak3" "teeworlds" "terraria" "terraria-tmodloader"
    "terraria-tshock" "terratech-worlds" "tes3mp" "the-bus" "the-forest" "the-front" "the-isle"
    "the-lord-of-the-rings-return-to-moria" "the-riftbreaker" "the-ship-murder-party" "tower-unite" "trackmania"
    "unciv" "unturned" "unvanquished" "urban-terror" "v-rising" "v-rising-bepinex" "valheim" "valheim-bepinex"
    "valheim-plus" "vein" "veloren" "venice-unleashed" "vintage-story" "voyagers-of-nera" "warfork" "warzone-2100"
    "windrose" "world-of-padman" "wreckfest" "wreckfest-2" "wurm-unlimited" "xonotic" "zandronum" "zombie-panic"
    "zombie-panic-source" "zombie-survival-game-online"
}

/// Settings that mean the same in every game.
pub static COMMON_GUIDE: LazyLock<GameGuide> =
    LazyLock::new(|| parse(include_str!("../../../eggs/settings/common.yaml")).expect("a test parses it"));

/// The guides by the id of their egg.
static BY_EGG: LazyLock<HashMap<String, GameGuide>> = LazyLock::new(|| {
    let ids = BUILTIN_EGGS.iter().filter_map(|source| Some(Egg::parse(source).ok()?.id.to_string()));
    ids.zip(GUIDES).filter_map(|(id, guide)| Some((id, parse(guide).ok()?))).collect()
});

/// What Demand knows about the egg `id`; nothing for an imported one.
pub fn guide(id: &str) -> GameGuide {
    BY_EGG.get(id).cloned().unwrap_or_default()
}

fn parse(source: &str) -> Result<GameGuide, serde_saphyr::Error> {
    serde_saphyr::from_str(source)
}

#[cfg(test)]
mod tests;
