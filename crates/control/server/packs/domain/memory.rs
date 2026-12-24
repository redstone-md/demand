//! How much memory a new server of a pack should get.

/// MiB for a pack whose mods are not known before it is installed, by its game: those before 1.7 were small.
pub fn memory_for(game_version: &str) -> u32 {
    let minor = game_version.split('.').nth(1).and_then(|minor| minor.parse::<u32>().ok());
    if game_version.starts_with("1.") && minor.is_some_and(|minor| minor < 7) { 3072 } else { 6144 }
}

/// MiB for a pack with `mods` mods: what such packs commonly ask of a server with a few players. The owner can
/// change it; this only saves them from the default that no pack starts with.
pub fn suggested_memory(mods: usize) -> u32 {
    match mods {
        0..=30 => 3072,
        31..=80 => 4096,
        81..=150 => 6144,
        151..=250 => 8192,
        251..=350 => 10_240,
        _ => 12_288,
    }
}
