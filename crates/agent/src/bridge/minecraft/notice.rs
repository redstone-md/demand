//! What a player reads while the server does not run, in English or Russian: the second line of the
//! multiplayer list, and why a join was turned away.

use serde_json::{Value, json};

/// Length of the progress bar, in `|` characters; they are 2 pixels wide in the game's font.
const BAR: u32 = 20;
/// Durations from here on are told in minutes.
const LONG: u32 = 180;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    #[default]
    En,
    Ru,
}

impl Language {
    /// Anything but `ru` is English.
    pub fn of(code: &str) -> Self {
        if code == "ru" { Self::Ru } else { Self::En }
    }

    pub fn pick<T>(self, en: T, ru: T) -> T {
        match self {
            Self::En => en,
            Self::Ru => ru,
        }
    }
}

/// Where the server is. `expected` is how many seconds its start takes, 0 while nobody measured one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Moment {
    Sleeping {
        expected: u32,
    },
    /// Asleep, and only its owner starts it.
    Off,
    /// Asleep, and only the players on its list start it.
    Listed,
    Starting {
        elapsed: u32,
        expected: u32,
    },
    /// Its world goes to another machine; `percent` of it is there.
    Moving {
        percent: u32,
    },
    /// Stopping, backing up or restoring; `queued` once a player's join waits for the end.
    Saving {
        queued: bool,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Notice {
    pub language: Language,
    pub moment: Moment,
}

fn part(text: impl Into<String>, color: &str) -> Value {
    json!({ "text": text.into(), "color": color })
}

impl Notice {
    /// The state as the second line of the multiplayer list.
    pub fn line(self) -> Vec<Value> {
        let say = |en: &'static str, ru: &'static str| self.language.pick(en, ru);
        match self.moment {
            Moment::Sleeping { expected } => {
                let mut line = vec![
                    part(say("Sleeping", "Спит"), "gray"),
                    part(say(" \u{2014} join to start", " \u{2014} зайдите, чтобы запустить"), "green"),
                ];
                if expected > 0 {
                    line.push(part(format!(" (~{})", self.length(expected)), "gray"));
                }
                line
            }
            Moment::Off => vec![part(say("Offline", "Выключен"), "gray")],
            Moment::Listed => vec![
                part(say("Sleeping", "Спит"), "gray"),
                part(say(" \u{2014} starts for players on its list", " \u{2014} запускают игроки из списка"), "green"),
            ],
            Moment::Starting { elapsed, expected } => {
                let starting = part(say("Starting ", "Запуск "), "yellow");
                if expected == 0 {
                    let so_far = self.length(elapsed);
                    let text = self.language.pick(format!("{so_far} so far"), format!("уже {so_far}"));
                    return vec![starting, part(text, "gray")];
                }
                let full = BAR.min(elapsed.saturating_mul(BAR) / expected);
                let bar = |count: u32| "|".repeat(count as usize);
                let mut line = vec![starting, part(bar(full), "green"), part(bar(BAR - full), "dark_gray")];
                line.push(if elapsed >= expected {
                    part(say(" almost ready", " почти готово"), "green")
                } else {
                    part(format!(" {}", self.progress(elapsed, expected)), "gray")
                });
                line
            }
            Moment::Moving { percent } => {
                let moving = part(say("Moving the world ", "Перевозим мир "), "yellow");
                let full = BAR * percent.min(100) / 100;
                let bar = |count: u32| "|".repeat(count as usize);
                let done = part(format!(" {percent}%"), "gray");
                vec![moving, part(bar(full), "green"), part(bar(BAR - full), "dark_gray"), done]
            }
            Moment::Saving { queued } => {
                let next = if queued {
                    say(" \u{2014} starts right after", " \u{2014} запустится сразу после")
                } else {
                    say(" \u{2014} join, it starts after", " \u{2014} зайдите, запустится следом")
                };
                vec![part(say("Saving the world", "Сохраняет мир"), "gold"), part(next, "gray")]
            }
        }
    }

    /// Why a join was turned away: what happens, and when to come back.
    pub fn disconnect(self) -> Vec<Value> {
        let say = |en: &'static str, ru: &'static str| self.language.pick(en.to_owned(), ru.to_owned());
        let (headline, color, advice) = match self.moment {
            Moment::Sleeping { expected: 0 } | Moment::Starting { expected: 0, .. } => (
                say("The server is starting.", "Сервер запускается."),
                "yellow",
                say("Join again in a minute or two.", "Зайдите снова через минуту-другую."),
            ),
            Moment::Off => (
                say("The server is off.", "Сервер выключен."),
                "gray",
                say("Ask its owner to start it.", "Попросите владельца его запустить."),
            ),
            Moment::Listed => (
                say("The server is asleep.", "Сервер спит."),
                "gray",
                say(
                    "Only players on its list can start it. Join once one of them has.",
                    "Запустить его могут только игроки из списка. Зайдите, когда кто-то из них это сделает.",
                ),
            ),
            Moment::Starting { elapsed, expected } if elapsed >= expected => (
                say("Almost ready.", "Почти готово."),
                "green",
                say("Join again in a few seconds.", "Зайдите снова через несколько секунд."),
            ),
            Moment::Sleeping { expected } => self.wait(expected),
            Moment::Starting { elapsed, expected } => self.wait(expected - elapsed),
            Moment::Moving { percent } => (
                self.language.pick(format!("Moving the world: {percent}%."), format!("Перевозим мир: {percent}%.")),
                "yellow",
                say(
                    "The server starts right after. Join again in a few minutes.",
                    "Сервер запустится сразу после. Зайдите снова через несколько минут.",
                ),
            ),
            Moment::Saving { .. } => (
                say("Saving the world.", "Сохраняем мир."),
                "gold",
                say(
                    "The server starts right after. Join again in a few minutes.",
                    "Сервер запустится сразу после. Зайдите снова через несколько минут.",
                ),
            ),
        };
        vec![part(headline, color), part(format!("\n\n{advice}"), "gray")]
    }

    /// The same in one line, for games that show no colours.
    pub fn plain(self) -> String {
        let parts = self.disconnect();
        parts.iter().filter_map(|part| part["text"].as_str()).map(str::trim).collect::<Vec<_>>().join(" ")
    }

    fn wait(self, left: u32) -> (String, &'static str, String) {
        // Rounded up to 5 seconds: the estimate is no better than that.
        let about = self.length(if left < LONG { left.div_ceil(5) * 5 } else { left });
        let headline =
            self.language.pick(format!("Starting: about {about} left."), format!("Запуск: осталось около {about}."));
        let minutes = left.div_ceil(60);
        let advice = match (left, self.language) {
            (..=15, Language::En) => "Join again in a few seconds.".to_owned(),
            (..=15, Language::Ru) => "Зайдите снова через несколько секунд.".to_owned(),
            (..=75, Language::En) => "Join again in a minute.".to_owned(),
            (..=75, Language::Ru) => "Зайдите снова через минуту.".to_owned(),
            (_, Language::En) => format!("Join again in {minutes} minutes."),
            (_, Language::Ru) => format!("Зайдите снова через {minutes} мин."),
        };
        (headline, "yellow", advice)
    }

    /// "35 of ~90 s", or in minutes for a long start.
    fn progress(self, elapsed: u32, expected: u32) -> String {
        let (done, total, unit) = if expected < LONG {
            (elapsed, expected, self.language.pick("s", "с"))
        } else {
            (elapsed / 60, expected.div_ceil(60), self.language.pick("min", "мин"))
        };
        format!("{done} {} ~{total} {unit}", self.language.pick("of", "из"))
    }

    pub fn length(self, seconds: u32) -> String {
        if seconds < LONG {
            format!("{seconds} {}", self.language.pick("s", "с"))
        } else {
            format!("{} {}", seconds.div_ceil(60), self.language.pick("min", "мин"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(parts: &[Value]) -> String {
        parts.iter().map(|part| part["text"].as_str().unwrap()).collect()
    }

    fn texts(language: Language, moment: Moment) -> (String, String) {
        let notice = Notice { language, moment };
        (read(&notice.line()), read(&notice.disconnect()))
    }

    #[test]
    fn a_start_is_told_with_what_passed_and_what_is_left() {
        let at = |elapsed, expected| texts(Language::En, Moment::Starting { elapsed, expected });
        assert_eq!(
            at(35, 90),
            (
                "Starting |||||||||||||||||||| 35 of ~90 s".into(),
                "Starting: about 55 s left.\n\nJoin again in a minute.".into()
            )
        );
        assert_eq!(at(130, 290).0, "Starting |||||||||||||||||||| 2 of ~5 min");
        assert_eq!(at(130, 290).1, "Starting: about 160 s left.\n\nJoin again in 3 minutes.");
        for late in [90, 5000] {
            assert_eq!(at(late, 90).0, "Starting |||||||||||||||||||| almost ready");
            assert_eq!(at(late, 90).1, "Almost ready.\n\nJoin again in a few seconds.");
        }
        assert_eq!(at(45, 0).0, "Starting 45 s so far", "the first start has no estimate");
        let bar = Notice { language: Language::En, moment: Moment::Starting { elapsed: 45, expected: 90 } }.line();
        assert_eq!((bar[1]["text"].as_str(), bar[1]["color"].as_str()), (Some("||||||||||"), Some("green")));
    }

    #[test]
    fn sleeping_and_saving_are_told_in_both_languages() {
        let sleeping = Moment::Sleeping { expected: 90 };
        assert_eq!(texts(Language::En, sleeping).0, "Sleeping \u{2014} join to start (~90 s)");
        assert_eq!(texts(Language::Ru, sleeping).0, "Спит \u{2014} зайдите, чтобы запустить (~90 с)");
        assert_eq!(texts(Language::Ru, sleeping).1, "Запуск: осталось около 90 с.\n\nЗайдите снова через 2 мин.");
        let moving = Moment::Moving { percent: 40 };
        assert_eq!(texts(Language::Ru, moving).0, "Перевозим мир |||||||||||||||||||| 40%");
        assert!(texts(Language::En, moving).1.starts_with("Moving the world: 40%."));
        let saving = |queued| texts(Language::En, Moment::Saving { queued });
        assert_eq!(saving(false).0, "Saving the world \u{2014} join, it starts after");
        assert_eq!(saving(true).0, "Saving the world \u{2014} starts right after");
        assert!(saving(false).1.starts_with("Saving the world.\n\nThe server starts right after."));
    }
}
