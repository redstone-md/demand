use std::collections::HashSet;

use super::*;

#[test]
fn values_keep_their_spaces_and_cannot_add_arguments() {
    let line = Command::new("serveredit").with("virtualserver_name", "a b|c/d\\ x=1\r\nquit").into_line();
    assert_eq!(line, r"serveredit virtualserver_name=a\sb\pc\/d\\\sx=1\nquit");
    let row = &rows(&line)[0];
    assert_eq!(row.text("virtualserver_name"), "a b|c/d\\ x=1\nquit");
}

/// Answers of server 3.13.9.
#[test]
fn channels_and_people_are_read() {
    let answer = "cid=1 pid=0 channel_order=0 channel_name=Lobby channel_topic=All\\shere channel_flag_default=1 \
                  channel_flag_password=0 channel_flag_permanent=1 channel_flag_semi_permanent=0 channel_codec=4 \
                  channel_maxclients=-1|cid=6 pid=0 channel_order=1 channel_name=[cspacer1]Games channel_topic \
                  channel_flag_password=1 channel_flag_permanent=0 channel_codec=5 channel_maxclients=2 \
                  channel_banner_gfx_url=https:\\/\\/a\\/b.png channel_icon_id=1641037503";
    let channels: Vec<_> = rows(answer).iter().filter_map(VoiceChannel::read).collect();
    assert_eq!((channels[0].topic.as_str(), channels[0].limit, channels[0].entry), ("All here", None, true));
    let games = &channels[1];
    assert_eq!((games.divider.as_deref(), games.limit), (Some("Games"), Some(2)));
    assert_eq!((games.picture.as_str(), games.icon.as_deref()), ("https://a/b.png", Some("lobby")));
    assert!(games.locked && games.music && games.temporary);

    let answer = "clid=4 cid=1 client_nickname=serveradmin client_type=1|clid=3 cid=6 client_database_id=9 client_nickname=Ann client_type=0 \
                  client_input_muted=1 client_output_muted=0 client_input_hardware=1 client_output_hardware=1 \
                  client_servergroups=6,8 client_country";
    let people: Vec<_> = rows(answer).iter().filter_map(VoicePerson::read).collect();
    assert_eq!((people.len(), people[0].who), (1, 9));
    assert_eq!((people[0].muted, people[0].deaf, people[0].groups.as_slice()), (true, false, &[6, 8][..]));
}

#[test]
fn dividers_get_a_name_of_their_own() {
    let taken = HashSet::from(["[*spacer1]═".to_owned()]);
    assert_eq!(Divider::of(" ").name(&taken), "[*spacer2]═");
    assert_eq!(Divider::of("Игры").name(&taken), "[cspacer1]Игры");
    assert_eq!(Divider::of("~ Games ~").name(&taken), "[cspacer1]~ Games ~");
    assert_eq!(Divider::read("[*spacer2]═").as_deref(), Some(""));
    assert_eq!(Divider::read("[Clan] Games"), None);
    for language in [Language::En, Language::Ru] {
        for place in layout(language) {
            let name = if place.divider { Divider::of(place.name).name(&taken) } else { place.name.to_owned() };
            assert!(name.chars().count() <= 40, "{name}");
            assert!(design_url("https://a", place.design, place.divider).is_some(), "{name}");
            assert!(place.divider || Icon::named(place.icon).is_some(), "{name}");
        }
    }
}
