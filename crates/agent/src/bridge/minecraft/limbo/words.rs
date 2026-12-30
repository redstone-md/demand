//! What a waiting player reads in the room: the boss bar with its progress, and the lines around it.

use serde_json::{Value, json};

use crate::bridge::minecraft::notice::{Language, Moment, Notice};
use crate::bridge::route::Route;

/// An estimate is never shown as done: only the running server is.
const NEARLY: f32 = 0.96;
/// Without an estimate the bar slows down towards the end; two thirds are reached after this many seconds.
const UNKNOWN: f32 = 60.0;
/// The length of the bar in the window.
const CELLS: usize = 20;

/// The boss bar's text and how full it is, 0 to 1.
pub fn bar(notice: Notice) -> (Value, f32) {
    let say = |en: &str, ru: &str| notice.language.pick(en.to_owned(), ru.to_owned());
    let (text, full) = match notice.moment {
        Moment::Starting { elapsed, expected: 0 } => (
            say("The server is starting", "Сервер запускается"),
            (1.0 - (-(elapsed as f32) / UNKNOWN).exp()).min(NEARLY),
        ),
        Moment::Starting { elapsed, expected } if elapsed >= expected => (say("Almost ready", "Почти готово"), NEARLY),
        Moment::Starting { elapsed, expected } => {
            let left = notice.length(expected - elapsed);
            let text = notice.language.pick(
                format!("The server is starting, about {left} left"),
                format!("Сервер запускается, осталось около {left}"),
            );
            (text, (elapsed as f32 / expected as f32).min(NEARLY))
        }
        Moment::Moving { percent } => (
            notice.language.pick(format!("Moving the world: {percent}%"), format!("Перевозим мир: {percent}%")),
            percent as f32 / 100.0,
        ),
        Moment::Saving { .. } => (
            say("Saving the world, the server starts right after", "Сохраняем мир, сервер запустится сразу после"),
            0.0,
        ),
        Moment::Sleeping { .. } | Moment::Off | Moment::Listed => (say("Waking the server", "Будим сервер"), 0.0),
    };
    (json!({ "text": text }), full)
}

/// The line above the hotbar: the owner's, if they wrote one.
pub fn hint(route: &Route) -> Value {
    if !route.hint.is_empty() {
        return json!({ "text": route.hint });
    }
    let text = route
        .language
        .pick("You will join by yourself, no need to do anything", "Вы зайдёте сами, нажимать ничего не нужно");
    json!({ "text": text })
}

/// The window of a client that waits without a world.
pub fn window(route: &Route) -> Value {
    let (text, full) = bar(route.notice());
    let done = (full * CELLS as f32).round() as usize;
    let cells = json!({ "text": "", "extra": [
        { "text": "█".repeat(done), "color": "green" },
        { "text": "█".repeat(CELLS - done), "color": "dark_gray" },
    ] });
    let line = |contents: Value| json!({ "type": "minecraft:plain_message", "contents": contents });
    json!({
        "type": "minecraft:notice",
        "title": { "text": route.title },
        "body": [line(text), line(cells), line(hint(route))],
        "can_close_with_escape": false,
        "pause": false,
        "after_action": "none",
        "action": { "label": { "text": route.language.pick("Waiting…", "Ждём…") } },
    })
}

/// Shown right before the player is sent on.
pub fn ready(language: Language) -> (Value, Value) {
    (
        json!({ "text": language.pick("Ready!", "Готово!"), "color": "green" }),
        json!({ "text": language.pick("Joining the server", "Заходим на сервер"), "color": "gray" }),
    )
}

/// Why a player who waited is turned away after all.
pub fn failed(language: Language) -> Value {
    json!({ "text": "", "extra": [
        { "text": language.pick("The server did not start.", "Сервер не запустился."), "color": "red" },
        {
            "text": language.pick("\n\nJoin again, or ask its owner.", "\n\nЗайдите ещё раз или спросите владельца."),
            "color": "gray",
        },
    ] })
}
