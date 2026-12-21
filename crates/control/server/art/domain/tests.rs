use super::*;

#[test]
fn builtin_steam_eggs_find_their_game_and_the_others_find_none() {
    let app = |name: &str| game_named(name).map(|game| game.app);
    for (name, id) in [
        ("7 Days To Die", 251570),
        ("ARK: Survival Ascended", 2399830),
        ("Counter-Strike 2", 730),
        ("Enshrouded", 1203620),
        ("Factorio", 427520),
        ("Garry's Mod - Reworked", 4000),
        ("Palworld", 1623730),
        ("Project Zomboid", 108600),
        ("Rust", 252490),
        ("Satisfactory", 526870),
        ("tModloader", 1281930),
        ("Terraria Vanilla", 105600),
        ("Unturned", 304930),
        ("V Rising", 1604030),
        ("Valheim (copy)", 892970),
    ] {
        assert_eq!(app(name), Some(id), "{name}");
    }
    for name in ["Paper", "Forge Minecraft", "Mumble Server", "Teamspeak3 Server", "Rust Generic", "Trust"] {
        assert_eq!(app(name), None, "{name}");
    }
}

#[test]
fn a_servers_choice_wins_over_its_eggs_and_the_eggs_over_steam() {
    let choice = |scope, id: &str, slot, source| ArtChoice { scope, subject_id: id.into(), slot, source };
    let choices = [
        choice(ArtScope::Server, "s1", ArtSlot::Banner, ArtSource::Preset("aurora".into())),
        choice(ArtScope::Egg, "e1", ArtSlot::Banner, ArtSource::Image("b".into())),
        choice(ArtScope::Egg, "e1", ArtSlot::Icon, ArtSource::Image("i".into())),
    ];
    let of = |server_id, egg_id| ArtView::resolve(Subject { server_id, egg_id, egg_name: "Valheim" }, &choices, true);
    let server = of(Some("s1"), "e1");
    assert_eq!((server.banner_url, server.banner_preset.as_deref()), (None, Some("aurora")));
    assert_eq!(
        (server.icon_url.as_deref(), server.custom_banner, server.custom_icon),
        (Some("/art/custom/i"), true, false)
    );
    let egg = of(None, "e1");
    assert_eq!((egg.banner_url.as_deref(), egg.custom_banner), (Some("/art/custom/b"), true));
    let plain = of(Some("s2"), "e2");
    assert!(plain.banner_url.is_some_and(|url| url.starts_with("/art/steam/892970/banner?v=")));
    let offline = Subject { server_id: None, egg_id: "e2", egg_name: "Valheim" };
    assert_eq!(ArtView::resolve(offline, &choices, false), ArtView::default());
}
