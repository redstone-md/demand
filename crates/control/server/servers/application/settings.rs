//! The owner's choices for a server, checked against its egg: name, image, memory and variables.

use std::collections::BTreeMap;

use demand_eggs::{Egg, Variable};
use voltrs::{Error, Result};

use crate::servers::domain::ServerVariable;

pub const MIN_MEMORY_MB: u32 = 256;
pub const MAX_MEMORY_MB: u32 = 262_144;
pub const DEFAULT_MEMORY_MB: u32 = 2048;
const MAX_NAME: usize = 48;

/// Form field that carries the value of egg variable `env`.
pub fn variable_field(env: &str) -> String {
    format!("var.{env}")
}

/// What the create and settings forms send, as text: the form decoder cannot coerce flattened fields.
pub struct ServerDraft {
    pub name: String,
    pub image: String,
    pub memory: String,
    /// Every other form field; egg variables arrive as `var.<ENV>`.
    pub fields: BTreeMap<String, String>,
}

/// Validated settings, ready to store.
pub struct Settings {
    pub name: String,
    pub image: String,
    pub memory_mb: u32,
    pub variables: Vec<ServerVariable>,
}

/// Whether the owner sees and sets this variable. Hidden variables are never editable, whatever the egg says.
pub fn owner_editable(variable: &Variable) -> bool {
    variable.viewable && variable.editable
}

impl ServerDraft {
    /// Checks the draft against `egg`. Variables the owner cannot edit keep `current` values, else the egg default.
    pub fn settle(self, egg: &Egg, current: &[ServerVariable]) -> Result<Settings> {
        let mut errors: Vec<(String, String)> = Vec::new();
        let name = self.name.trim().to_owned();
        if name.is_empty() || name.chars().count() > MAX_NAME {
            errors.push(("name".into(), format!("Use 1 to {MAX_NAME} characters")));
        }
        let image = match egg.images.iter().find(|image| image.reference == self.image) {
            Some(image) => image.reference.clone(),
            None if self.image.is_empty() && egg.images.len() == 1 => egg.images[0].reference.clone(),
            None => {
                errors.push(("image".into(), "Choose one of the egg's images".into()));
                String::new()
            }
        };
        let memory_mb = match self.memory.trim().parse::<u32>() {
            Ok(memory) if (MIN_MEMORY_MB..=MAX_MEMORY_MB).contains(&memory) => memory,
            _ => {
                errors.push(("memory".into(), format!("Use {MIN_MEMORY_MB} to {MAX_MEMORY_MB} MiB")));
                0
            }
        };
        let variables = egg
            .variables
            .iter()
            .map(|variable| {
                let kept = || current.iter().find(|v| v.env == variable.env).map(|v| v.value.clone());
                let value = if owner_editable(variable) {
                    let field = variable_field(&variable.env);
                    let value = self.fields.get(&field).map(|value| value.trim().to_owned()).unwrap_or_default();
                    if let Err(failure) = variable.check(&value) {
                        errors.push((field, format!("{} {failure}", variable.name)));
                    }
                    value
                } else {
                    kept().unwrap_or_else(|| variable.default.clone())
                };
                ServerVariable { env: variable.env.clone(), value }
            })
            .collect();
        if errors.is_empty() {
            Ok(Settings { name, image, memory_mb, variables })
        } else {
            Err(Error::validation(errors))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EGG: &str = r#"{"meta":{"version":"PTDL_v2"},"name":"Test","author":"a@b.c","startup":"run",
        "docker_images":{"Java 21":"ghcr.io/java:21"},"config":{"stop":"stop"},
        "variables":[
            {"name":"Port","env_variable":"PORT","default_value":"25565","rules":"required|integer|between:1024,65535"},
            {"name":"Secret","env_variable":"SECRET","default_value":"egg","user_viewable":false,"user_editable":true}
        ]}"#;

    fn draft(port: &str) -> ServerDraft {
        let fields = BTreeMap::from([
            ("var.PORT".to_owned(), port.to_owned()),
            ("var.SECRET".to_owned(), "from the form".to_owned()),
        ]);
        ServerDraft { name: "World".into(), image: String::new(), memory: "1024".into(), fields }
    }

    #[test]
    fn hidden_variables_keep_their_value_and_ignore_the_form() {
        let egg = Egg::parse(EGG).unwrap();
        let current = [ServerVariable { env: "SECRET".into(), value: "set by an admin".into() }];
        let settings = draft("30000").settle(&egg, &current).unwrap();
        assert_eq!(settings.image, "ghcr.io/java:21");
        assert_eq!(settings.variables[0].value, "30000");
        assert_eq!(settings.variables[1].value, "set by an admin");
    }

    #[test]
    fn invalid_variables_are_reported_under_their_field() {
        let egg = Egg::parse(EGG).unwrap();
        let error = draft("80").settle(&egg, &[]).err().unwrap();
        let fields = error.field_errors().unwrap();
        assert_eq!(fields["var.PORT"], ["Port must be between 1024 and 65535"]);
    }
}
