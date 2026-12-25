//! What the create and settings forms need to know about an egg: its images and the variables the owner sets.

use demand_eggs::Egg;
use voltrs::prelude::*;

use crate::art::domain::ArtView;
use crate::games::domain::Edition;
use crate::servers::application::{
    PlayerSource, java_properties, needs_eula, owner_editable, player_source, variable_field,
};
use crate::servers::domain::ServerVariable;

#[model]
pub struct ImageChoice {
    pub label: String,
    pub reference: String,
}

#[model]
pub struct VariableField {
    /// The form field name, `var.<ENV>`.
    pub field: String,
    pub name: String,
    pub description: String,
    /// The server's value, or the egg default on a new server.
    pub value: String,
    pub required: bool,
    /// Read-only variables are shown but not sent.
    pub editable: bool,
}

#[model]
pub struct EggForm {
    pub id: String,
    pub name: String,
    /// The game and its server program, such as "Minecraft · Paper".
    pub game: String,
    /// The game whose programs to go back to, when it has several.
    pub family: Option<String>,
    pub description: String,
    pub art: ArtView,
    pub images: Vec<ImageChoice>,
    pub variables: Vec<VariableField>,
    /// A Minecraft Java server, whose `server.properties` has its own editor.
    pub properties: bool,
    /// Demand can count the game's players, so an empty server can sleep.
    pub counts_players: bool,
    /// A TeamSpeak 3 server, whose channels and people have their own tab.
    pub voice: bool,
    /// The game asks for the Minecraft EULA; the forms show the consent.
    pub eula: bool,
}

impl EggForm {
    /// The form for `egg`, filled with `current` values where the server has them.
    pub fn new(egg: &Egg, current: &[ServerVariable], art: ArtView) -> Self {
        let mut variables: Vec<_> = egg.variables.iter().filter(|variable| variable.viewable).collect();
        variables.sort_by_key(|variable| variable.sort.unwrap_or(i64::MAX));
        Self {
            id: egg.id.to_string(),
            name: egg.name.clone(),
            game: Edition::title(&egg.name),
            family: Edition::of(&egg.name).map(|edition| edition.family.id.to_owned()),
            description: egg.description.clone(),
            art,
            images: egg
                .images
                .iter()
                .map(|image| ImageChoice { label: image.label.clone(), reference: image.reference.clone() })
                .collect(),
            variables: variables
                .into_iter()
                .map(|variable| VariableField {
                    field: variable_field(&variable.env),
                    name: variable.name.clone(),
                    description: variable.description.clone(),
                    value: current
                        .iter()
                        .find(|value| value.env == variable.env)
                        .map_or_else(|| variable.default.clone(), |value| value.value.clone()),
                    required: variable.rules.iter().any(|rule| rule == "required"),
                    editable: owner_editable(variable),
                })
                .collect(),
            properties: java_properties(egg).is_some(),
            counts_players: player_source(egg).is_some(),
            voice: player_source(egg) == Some(PlayerSource::Teamspeak),
            eula: needs_eula(egg),
        }
    }
}
