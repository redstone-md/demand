//! What a game's settings mean to people: names in both languages, the section each is in and the control that
//! fits it. Eggs only have a name and a description in English, and rules made for a text field.

mod control;

use demand_eggs::{Egg, Variable};
use serde::Deserialize;
use voltrs::prelude::*;

pub use control::{SettingControl, SettingOption};

/// A text in the languages of the interface.
#[model]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Words {
    pub en: String,
    pub ru: String,
}

impl Words {
    /// The same text in both languages, for what nobody translated.
    pub fn same(text: &str) -> Self {
        Self { en: text.to_owned(), ru: text.to_owned() }
    }
}

/// The section of the form a setting is in.
#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum SettingGroup {
    /// The name and what players see in the list.
    Main,
    /// Slots, passwords and who runs the server.
    Access,
    /// The map or world and how it is made and saved.
    World,
    /// How the game plays.
    Rules,
    /// Ports and addresses.
    Network,
    /// The version, mods and updates.
    Updates,
    /// What only matters when something does not work.
    Advanced,
}

/// A game as Demand explains it, from `eggs/settings/<game>.yaml`.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameGuide {
    pub about: Option<Words>,
    /// The memory a new server for a few friends starts with, in MiB.
    pub memory: Option<u32>,
    /// The port the game uses unless told otherwise; players need not type it where the game assumes it.
    pub port: Option<u16>,
    #[serde(default)]
    pub settings: Vec<SettingGuide>,
}

/// One setting as Demand explains it. What it leaves out comes from the egg's rules.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SettingGuide {
    pub env: String,
    pub group: SettingGroup,
    pub label: Words,
    pub hint: Option<Words>,
    /// Names for the values, or values to suggest when the rules take any.
    #[serde(default)]
    pub options: Vec<SettingOption>,
    /// The value of a switch that is on, and off, where the rules do not tell.
    pub on: Option<String>,
    pub off: Option<String>,
    pub min: Option<f64>,
    pub max: Option<f64>,
    /// Several lines of text, or text to hide.
    #[serde(default)]
    pub long: bool,
    #[serde(default)]
    pub secret: bool,
    /// Demand makes up a value for a new server, such as an administrator's password nobody should leave at a default.
    #[serde(default)]
    pub generate: bool,
}

/// A setting ready for the form.
pub struct Setting {
    /// The place of its group and then of the setting in the guide.
    pub order: (u8, usize),
    pub group: SettingGroup,
    pub label: Words,
    pub hint: Option<Words>,
    pub control: SettingControl,
}

impl GameGuide {
    /// How to show `variable`: by this guide, else by `common`, which explains what many games share, else by the egg.
    pub fn setting(&self, common: &Self, variable: &Variable) -> Setting {
        let own = self.find(&variable.env);
        let place = own.map_or(usize::MAX, |(place, _)| place);
        match own.or_else(|| common.find(&variable.env)) {
            Some((_, guide)) => Setting {
                order: (guide.group as u8, place),
                group: guide.group,
                label: guide.label.clone(),
                hint: guide.hint.clone(),
                control: SettingControl::of(variable, Some(guide)),
            },
            None => Setting {
                order: (SettingGroup::Rules as u8, place),
                group: SettingGroup::Rules,
                label: Words::same(&variable.name),
                hint: Some(&variable.description).filter(|text| !text.is_empty()).map(|text| Words::same(text)),
                control: SettingControl::of(variable, None),
            },
        }
    }

    /// Values for the settings of a new server of `egg` that nobody should share with other servers.
    pub fn generated<'a>(&'a self, egg: &'a Egg) -> impl Iterator<Item = (String, String)> + 'a {
        let wanted = self.settings.iter().filter(|setting| setting.generate);
        let empty = |env: &str| egg.variables.iter().any(|variable| variable.env == env && variable.default.is_empty());
        wanted.filter(move |setting| empty(&setting.env)).map(|setting| (setting.env.clone(), password()))
    }

    fn find(&self, env: &str) -> Option<(usize, &SettingGuide)> {
        self.settings.iter().enumerate().find(|(_, setting)| setting.env == env)
    }
}

/// Letters and digits only, so every game's configuration takes it, and short enough to type.
fn password() -> String {
    let mut text = uuid::Uuid::new_v4().simple().to_string();
    text.truncate(12);
    text
}
