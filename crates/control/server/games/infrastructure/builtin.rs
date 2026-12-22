//! Eggs that ship with Demand, from the MIT-licensed pterodactyl/panel and pelican-eggs repositories;
//! `eggs/NOTICE.md` lists where each one comes from.

/// The source text of every built-in egg.
pub const BUILTIN_EGGS: &[&str] = &[
    include_str!("../../../eggs/7-days-to-die.json"),
    include_str!("../../../eggs/ark-survival-ascended.json"),
    include_str!("../../../eggs/counter-strike-2.json"),
    include_str!("../../../eggs/enshrouded.json"),
    include_str!("../../../eggs/factorio.json"),
    include_str!("../../../eggs/garrys-mod.json"),
    include_str!("../../../eggs/minecraft-bedrock.json"),
    include_str!("../../../eggs/minecraft-fabric.json"),
    include_str!("../../../eggs/minecraft-forge.json"),
    include_str!("../../../eggs/minecraft-neoforge.json"),
    include_str!("../../../eggs/minecraft-paper.json"),
    include_str!("../../../eggs/minecraft-purpur.json"),
    include_str!("../../../eggs/minecraft-vanilla.json"),
    include_str!("../../../eggs/minecraft-velocity.json"),
    include_str!("../../../eggs/mumble.json"),
    include_str!("../../../eggs/palworld.json"),
    include_str!("../../../eggs/project-zomboid.json"),
    include_str!("../../../eggs/rust.json"),
    include_str!("../../../eggs/satisfactory.json"),
    include_str!("../../../eggs/teamspeak3.json"),
    include_str!("../../../eggs/terraria.json"),
    include_str!("../../../eggs/terraria-tmodloader.json"),
    include_str!("../../../eggs/unturned.json"),
    include_str!("../../../eggs/v-rising.json"),
    include_str!("../../../eggs/valheim.json"),
];

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use demand_eggs::Egg;

    #[test]
    fn every_built_in_egg_parses_under_its_own_id() {
        let mut ids = HashSet::new();
        for source in super::BUILTIN_EGGS {
            let egg = Egg::parse(source).unwrap_or_else(|error| panic!("{error}"));
            assert!(ids.insert(egg.id), "{} shares its id with another egg", egg.name);
            assert!(!egg.images.is_empty(), "{} has no runtime image", egg.name);
        }
    }
}
