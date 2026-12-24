//! One notification, ready to be written in the markup of a service.

use super::{What, words};
use crate::mail::Lang;

/// A text with named gaps and what fills them. Names, a cloud's own words and other values come from people and
/// programs outside, so a service writes them apart from the text and escapes them.
#[derive(Clone, Debug, PartialEq)]
pub struct Message {
    text: &'static str,
    values: Vec<(&'static str, String)>,
    /// The page of the panel it leads to.
    link: Option<String>,
}

impl Message {
    pub fn new(what: &What, name: &str, lang: Lang, link: String) -> Self {
        let mut values = what.values();
        values.push(("name", name.to_owned()));
        for (_, value) in &mut values {
            // A line break would let a name look like a message of its own.
            let words = value.split(|c: char| c.is_control() || c.is_whitespace()).filter(|word| !word.is_empty());
            *value = words.collect::<Vec<_>>().join(" ");
        }
        Self { text: what.words(lang), values, link: Some(link) }
    }

    pub fn test(lang: Lang) -> Self {
        Self { text: words::test(lang), values: Vec::new(), link: None }
    }

    /// The whole message: `text` writes Demand's own words, `value` a value from outside.
    pub fn render(&self, text: impl Fn(&str) -> String, value: impl Fn(&str) -> String) -> String {
        let mut out = String::new();
        let mut rest = self.text;
        while let Some((before, after)) = rest.split_once('{') {
            let (name, after) = after.split_once('}').unwrap_or((after, ""));
            out.push_str(&text(before));
            if let Some((_, found)) = self.values.iter().find(|(key, _)| *key == name) {
                out.push_str(&value(found));
            }
            rest = after;
        }
        out.push_str(&text(rest));
        if let Some(link) = &self.link {
            out.push('\n');
            out.push_str(&text(link));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_gap_of_every_text_is_filled() {
        let every = [
            What::Crashed { restart: Some((1, 3)) },
            What::Crashed { restart: None },
            What::InstallFailed,
            What::GaveUp { attempts: 3 },
            What::NoRoom,
            What::BackupFailed { reason: "no space".into() },
            What::CloudMachineFailed { reason: "no quota".into() },
            What::MachineOffline { minutes: 5, servers: vec!["SMP".into()] },
            What::MachineBack,
            What::DiskNearlyFull { free_bytes: 1 << 30 },
            What::BudgetLow { left: 5.0, credits: 100.0 },
            What::BudgetSpent,
            What::PlayerJoined,
            What::ServerReady,
        ];
        for what in every {
            for lang in [Lang::En, Lang::Ru] {
                let gaps = what.words(lang).matches('{').count();
                let filled = std::cell::Cell::new(0);
                let message = Message::new(&what, "n", lang, String::new());
                message.render(str::to_owned, |value| {
                    filled.set(filled.get() + 1);
                    value.to_owned()
                });
                assert_eq!(filled.get(), gaps, "{what:?} {lang:?}");
            }
        }
    }
}
