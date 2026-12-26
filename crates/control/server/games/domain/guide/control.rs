//! The control that fits a setting, from the egg's validation rules and what the guide adds.

use demand_eggs::Variable;
use voltrs::prelude::*;

use super::{SettingGuide, Words};

/// Pairs that mean on and off, in the spellings eggs use.
const SWITCHES: [(&str, &str); 9] = [
    ("1", "0"),
    ("true", "false"),
    ("True", "False"),
    ("TRUE", "FALSE"),
    ("yes", "no"),
    ("Yes", "No"),
    ("on", "off"),
    ("On", "Off"),
    ("enabled", "disabled"),
];

const SECRETS: [&str; 7] = ["PASS", "SRV_PW", "_PW", "TOKEN", "SECRET", "STEAM_ACC", "LICENSE"];

/// A value and what it is called.
#[model]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SettingOption {
    pub value: String,
    pub label: Words,
}

/// How a setting is changed.
#[model]
#[derive(Clone, Debug, PartialEq)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum SettingControl {
    Text {
        max: Option<u32>,
    },
    /// Several lines.
    Long {
        max: Option<u32>,
    },
    /// Hidden until asked for.
    Secret {
        max: Option<u32>,
    },
    Number {
        min: Option<f64>,
        max: Option<f64>,
        whole: bool,
    },
    Switch {
        on: String,
        off: String,
    },
    /// One of these.
    Select {
        options: Vec<SettingOption>,
    },
    /// Any text, with these to pick from.
    Suggest {
        options: Vec<SettingOption>,
    },
}

impl SettingControl {
    pub fn of(variable: &Variable, guide: Option<&SettingGuide>) -> Self {
        let rules = Rules(&variable.rules);
        let named = guide.map(|guide| guide.options.as_slice()).unwrap_or_default();
        if let Some((on, off)) = switch(variable, &rules, guide) {
            return Self::Switch { on, off };
        }
        if let Some(values) = rules.values() {
            let label =
                |value: &str| named.iter().find(|option| option.value == value).map(|option| option.label.clone());
            let options = values.into_iter().map(|value| SettingOption {
                label: label(value).unwrap_or_else(|| Words::same(value)),
                value: value.to_owned(),
            });
            // A value that may be left out is an answer too.
            let none = (!rules.has("required"))
                .then(|| SettingOption {
                    label: label("").unwrap_or_else(|| Words::same("—")), value: String::new()
                });
            let mut options: Vec<_> = none.into_iter().chain(options).collect();
            options.dedup_by(|one, other| one.value == other.value);
            return Self::Select { options };
        }
        if !named.is_empty() {
            return Self::Suggest { options: named.to_vec() };
        }
        let (low, high) = rules.bounds();
        if ["integer", "int", "numeric"].iter().any(|rule| rules.has(rule)) {
            return Self::Number {
                min: guide.and_then(|guide| guide.min).or(low),
                max: guide.and_then(|guide| guide.max).or(high),
                whole: !rules.has("numeric") || !variable.default.contains('.') && !rules.decimal(),
            };
        }
        // Lengths, for text.
        let max = high.map(|max| max as u32);
        if guide.is_some_and(|guide| guide.long) {
            Self::Long { max }
        } else if guide.is_some_and(|guide| guide.secret) || SECRETS.iter().any(|part| variable.env.contains(part)) {
            Self::Secret { max }
        } else {
            Self::Text { max }
        }
    }
}

struct Rules<'a>(&'a [String]);

impl<'a> Rules<'a> {
    fn has(&self, name: &str) -> bool {
        self.0.iter().any(|rule| rule == name)
    }

    fn argument(&self, name: &str) -> Option<&'a str> {
        self.0.iter().find_map(|rule| rule.strip_prefix(name)?.strip_prefix(':'))
    }

    fn values(&self) -> Option<Vec<&'a str>> {
        Some(self.argument("in")?.split(',').collect())
    }

    fn bounds(&self) -> (Option<f64>, Option<f64>) {
        let number = |text: &str| text.trim().parse().ok();
        if let Some((low, high)) = self.argument("between").and_then(|bounds| bounds.split_once(',')) {
            return (number(low), number(high));
        }
        (self.argument("min").and_then(number), self.argument("max").and_then(number))
    }

    /// Whether a bound has a fraction, so the value may too.
    fn decimal(&self) -> bool {
        ["between", "min", "max"].iter().any(|name| self.argument(name).is_some_and(|bound| bound.contains('.')))
    }
}

/// The values of a setting that is on or off.
fn switch(variable: &Variable, rules: &Rules, guide: Option<&SettingGuide>) -> Option<(String, String)> {
    if let Some((on, off)) = guide.and_then(|guide| guide.on.clone().zip(guide.off.clone())) {
        return Some((on, off));
    }
    let owned = |(on, off): &(&str, &str)| ((*on).to_owned(), (*off).to_owned());
    if let Some(values) = rules.values() {
        // The guide's names say more than on and off.
        if guide.is_some_and(|guide| !guide.options.is_empty()) || values.len() != 2 {
            return None;
        }
        return SWITCHES.iter().find(|(on, off)| values.contains(on) && values.contains(off)).map(owned);
    }
    if !rules.has("boolean") && !rules.has("bool") {
        return None;
    }
    // Laravel's boolean takes both spellings; the egg's default shows which one the game reads.
    let words = ["true", "false"].contains(&variable.default.as_str());
    Some(owned(if words { &("true", "false") } else { &("1", "0") }))
}
