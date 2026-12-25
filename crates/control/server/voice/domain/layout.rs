//! A ready set of channels for a group of friends, added below what a server already has.

use voltrs::prelude::*;

#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    En,
    Ru,
}

/// One channel or divider of the set.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub name: &'static str,
    pub topic: &'static str,
    /// Names from `looks`; an empty icon is none.
    pub icon: &'static str,
    pub design: &'static str,
    pub limit: Option<u32>,
    pub music: bool,
    pub divider: bool,
    /// Nobody can speak here.
    pub quiet: bool,
}

const ROOM: Place =
    Place { name: "", topic: "", icon: "", design: "", limit: None, music: false, divider: false, quiet: false };

const fn heading(name: &'static str, design: &'static str) -> Place {
    Place { name, design, divider: true, ..ROOM }
}

const fn room(name: &'static str, icon: &'static str, design: &'static str) -> Place {
    Place { name, icon, design, ..ROOM }
}

const fn small(limit: u32, place: Place) -> Place {
    Place { limit: Some(limit), ..place }
}

const fn music(place: Place) -> Place {
    Place { music: true, ..place }
}

const fn quiet(place: Place) -> Place {
    Place { quiet: true, ..place }
}

const EN: [Place; 13] = [
    heading("Talk", "sunset"),
    room("Chatter", "talk", "sunset"),
    room("Kitchen", "kitchen", "ember"),
    small(2, room("Just two", "two", "rose")),
    music(room("Music", "music", "violet")),
    music(room("Films and streams", "cinema", "scarlet")),
    heading("Games", "synth"),
    room("Playing 1", "game", "synth"),
    room("Playing 2", "game", "cyan"),
    small(5, room("Five", "five", "amber")),
    heading("Yours", "night"),
    Place { topic: "Make a channel inside; it goes once everyone has left", ..room("Your own room", "own", "glacier") },
    quiet(room("AFK", "afk", "night")),
];

const RU: [Place; 13] = [
    heading("Общение", "sunset"),
    room("Болталка", "talk", "sunset"),
    room("Кухня", "kitchen", "ember"),
    small(2, room("Вдвоём", "two", "rose")),
    music(room("Музыка", "music", "violet")),
    music(room("Кино и стримы", "cinema", "scarlet")),
    heading("Игры", "synth"),
    room("Играем 1", "game", "synth"),
    room("Играем 2", "game", "cyan"),
    small(5, room("Пятёрка", "five", "amber")),
    heading("Своё", "night"),
    Place {
        topic: "Создай канал внутри, он исчезнет, когда все выйдут", ..room("Своя комната", "own", "glacier")
    },
    quiet(room("AFK", "afk", "night")),
];

pub fn layout(language: Language) -> &'static [Place] {
    match language {
        Language::En => &EN,
        Language::Ru => &RU,
    }
}
