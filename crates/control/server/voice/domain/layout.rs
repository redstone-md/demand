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
    pub limit: Option<u32>,
    pub music: bool,
    pub divider: bool,
    /// Nobody can speak here.
    pub quiet: bool,
}

const ROOM: Place = Place { name: "", topic: "", limit: None, music: false, divider: false, quiet: false };

const fn room(name: &'static str) -> Place {
    Place { name, ..ROOM }
}

const fn heading(name: &'static str) -> Place {
    Place { name, divider: true, ..ROOM }
}

const fn small(name: &'static str, limit: u32) -> Place {
    Place { name, limit: Some(limit), ..ROOM }
}

const fn music(name: &'static str) -> Place {
    Place { name, music: true, ..ROOM }
}

const fn quiet(name: &'static str) -> Place {
    Place { name, quiet: true, ..ROOM }
}

const EN: [Place; 13] = [
    heading("Talk"),
    room("💬 Chatter"),
    room("☕ Kitchen"),
    small("🔒 Just two", 2),
    music("🎵 Music"),
    music("🎬 Films and streams"),
    heading("Games"),
    room("🎮 Playing 1"),
    room("🎮 Playing 2"),
    small("🎯 Five", 5),
    heading("Yours"),
    Place { topic: "Make a channel inside; it goes once everyone has left", ..room("➕ Your own room") },
    quiet("💤 AFK"),
];

const RU: [Place; 13] = [
    heading("Общение"),
    room("💬 Болталка"),
    room("☕ Кухня"),
    small("🔒 Вдвоём", 2),
    music("🎵 Музыка"),
    music("🎬 Кино и стримы"),
    heading("Игры"),
    room("🎮 Играем 1"),
    room("🎮 Играем 2"),
    small("🎯 Пятёрка", 5),
    heading("Своё"),
    Place { topic: "Создай канал внутри, он исчезнет, когда все выйдут", ..room("➕ Своя комната") },
    quiet("💤 AFK"),
];

pub fn layout(language: Language) -> &'static [Place] {
    match language {
        Language::En => &EN,
        Language::Ru => &RU,
    }
}
