//! The owner's choices for a server, checked against its egg: name, image, memory and variables.

use std::collections::BTreeMap;

use demand_eggs::{Egg, Variable};
use voltrs::{Error, Result};

use crate::servers::domain::{IdlePolicy, MIN_PORT, ServerVariable};

pub const MIN_MEMORY_MB: u32 = 256;
pub const MAX_MEMORY_MB: u32 = 262_144;
pub const DEFAULT_MEMORY_MB: u32 = 2048;
pub const DEFAULT_PORT: u16 = 25565;
/// Minutes without players before a server stops, unless the owner says otherwise.
pub const DEFAULT_IDLE_AFTER: u32 = 10;
/// A day: past that, an empty server is better stopped by hand or never.
pub const MAX_IDLE_AFTER: u32 = 1440;
const MAX_NAME: usize = 48;
/// The machine field's value for automatic placement in the cheapest cloud.
pub const AUTO_MACHINE: &str = "auto";
/// The machine field's value for automatic placement that leaves out the owner's own machines.
pub const CLOUD_MACHINE: &str = "cloud";
const SPOT_MARKET: &str = "spot";

/// Form field that carries the value of egg variable `env`.
pub fn variable_field(env: &str) -> String {
    format!("var.{env}")
}

/// What the general settings form sends, as text: the form decoder cannot coerce flattened fields.
pub struct GeneralDraft {
    pub name: String,
    pub image: String,
    pub memory: String,
    /// A machine id, `auto` for an own machine or else the cheapest cloud one, `cloud` for the latter only, or
    /// empty for none.
    pub machine: String,
    /// `spot` when an automatic server's machine is bought as spot; anything else is on-demand.
    pub market: String,
    pub port: String,
    /// Minutes without players before the server stops; `0` never, empty for the default.
    pub idle_after: String,
    /// `sleep`, `release`, `auto` or empty for the default.
    pub idle_policy: String,
    /// `on` when the owner accepts the Minecraft EULA.
    pub eula: String,
    /// `on` when Demand restarts the server after a crash.
    pub auto_restart: String,
}

/// What the create form sends: the general settings and the egg variables, as `var.<ENV>` fields.
pub struct ServerDraft {
    pub general: GeneralDraft,
    pub fields: BTreeMap<String, String>,
}

/// Validated general settings, ready to store.
pub struct General {
    pub name: String,
    pub image: String,
    pub memory_mb: u32,
    /// Checked against the owner's machines by the service.
    pub machine_id: Option<String>,
    /// Placed in the owner's cheapest cloud instead of on a chosen machine.
    pub auto_placed: bool,
    pub auto_spot: bool,
    pub auto_cloud: bool,
    pub port: u16,
    pub idle_after: u32,
    pub idle_policy: Option<IdlePolicy>,
    pub eula_accepted: bool,
    pub auto_restart: bool,
}

/// Validated settings of a new server.
pub struct Settings {
    pub general: General,
    pub variables: Vec<ServerVariable>,
}

type FieldErrors = Vec<(String, String)>;

/// Whether the owner sees and sets this variable. Hidden variables are never editable, whatever the egg says.
pub fn owner_editable(variable: &Variable) -> bool {
    variable.viewable && variable.editable
}

fn finish<T>(value: T, errors: FieldErrors) -> Result<T> {
    if errors.is_empty() { Ok(value) } else { Err(Error::validation(errors)) }
}

impl GeneralDraft {
    /// Checks name, image and memory against `egg`.
    pub fn settle(self, egg: &Egg) -> Result<General> {
        let mut errors = Vec::new();
        let general = self.check(egg, &mut errors);
        finish(general, errors)
    }

    fn check(self, egg: &Egg, errors: &mut FieldErrors) -> General {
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
        let port = match self.port.trim().parse::<u16>() {
            Ok(port) if port >= MIN_PORT => port,
            _ => {
                errors.push(("port".into(), format!("Use {MIN_PORT} to 65535")));
                0
            }
        };
        let idle_after = match self.idle_after.trim() {
            "" => DEFAULT_IDLE_AFTER,
            text => text.parse::<u32>().ok().filter(|minutes| *minutes <= MAX_IDLE_AFTER).unwrap_or_else(|| {
                errors.push(("idleAfter".into(), format!("Use 0 to {MAX_IDLE_AFTER} minutes")));
                0
            }),
        };
        let idle_policy = match self.idle_policy.trim() {
            "" | "auto" => None,
            text => IdlePolicy::parse(text).or_else(|| {
                errors.push(("idlePolicy".into(), "Choose auto, sleep or release".into()));
                None
            }),
        };
        let machine = self.machine.trim();
        let auto_cloud = machine == CLOUD_MACHINE;
        let auto_placed = auto_cloud || machine == AUTO_MACHINE;
        let auto_spot = auto_placed && self.market.trim() == SPOT_MARKET;
        let machine_id = (!machine.is_empty() && !auto_placed).then(|| machine.to_owned());
        let eula_accepted = self.eula.trim() == "on";
        General {
            name,
            image,
            memory_mb,
            machine_id,
            auto_placed,
            auto_spot,
            auto_cloud,
            port,
            idle_after,
            idle_policy,
            eula_accepted,
            auto_restart: self.auto_restart.trim() == "on",
        }
    }
}

/// Checks the `var.<ENV>` fields against `egg`. Variables the owner cannot edit keep `current` values,
/// else the egg default.
pub fn settle_variables(
    egg: &Egg,
    fields: &BTreeMap<String, String>,
    current: &[ServerVariable],
) -> Result<Vec<ServerVariable>> {
    let mut errors = Vec::new();
    let variables = check_variables(egg, fields, current, &mut errors);
    finish(variables, errors)
}

fn check_variables(
    egg: &Egg,
    fields: &BTreeMap<String, String>,
    current: &[ServerVariable],
    errors: &mut FieldErrors,
) -> Vec<ServerVariable> {
    egg.variables
        .iter()
        .map(|variable| {
            let kept = || current.iter().find(|v| v.env == variable.env).map(|v| v.value.clone());
            let value = if owner_editable(variable) {
                let field = variable_field(&variable.env);
                let value = fields.get(&field).map(|value| value.trim().to_owned()).unwrap_or_default();
                if let Err(failure) = variable.check(&value) {
                    errors.push((field, format!("This value {failure}")));
                }
                value
            } else {
                kept().unwrap_or_else(|| variable.default.clone())
            };
            ServerVariable { env: variable.env.clone(), value }
        })
        .collect()
}

impl ServerDraft {
    /// Checks a new server against `egg`, reporting every invalid field at once. Variables the owner cannot edit
    /// take their value from `suggested`, else the egg default.
    pub fn settle(self, egg: &Egg, suggested: &[ServerVariable]) -> Result<Settings> {
        let mut errors = Vec::new();
        let general = self.general.check(egg, &mut errors);
        let variables = check_variables(egg, &self.fields, suggested, &mut errors);
        finish(Settings { general, variables }, errors)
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

    fn fields(port: &str) -> BTreeMap<String, String> {
        BTreeMap::from([
            ("var.PORT".to_owned(), port.to_owned()),
            ("var.SECRET".to_owned(), "from the form".to_owned()),
        ])
    }

    #[test]
    fn hidden_variables_keep_their_value_and_ignore_the_form() {
        let egg = Egg::parse(EGG).unwrap();
        let current = [ServerVariable { env: "SECRET".into(), value: "set by an admin".into() }];
        let variables = settle_variables(&egg, &fields("30000"), &current).unwrap();
        assert_eq!(variables[0].value, "30000");
        assert_eq!(variables[1].value, "set by an admin");
    }

    #[test]
    fn every_invalid_field_is_reported_under_its_name() {
        let egg = Egg::parse(EGG).unwrap();
        let general = GeneralDraft {
            name: " ".into(),
            image: String::new(),
            memory: "1024".into(),
            machine: String::new(),
            market: String::new(),
            port: "25565".into(),
            idle_after: String::new(),
            idle_policy: String::new(),
            eula: String::new(),
            auto_restart: String::new(),
        };
        let error = ServerDraft { general, fields: fields("80") }.settle(&egg, &[]).err().unwrap();
        let errors = error.field_errors().unwrap();
        assert_eq!(errors["var.PORT"], ["This value must be between 1024 and 65535"]);
        assert_eq!(errors["name"], ["Use 1 to 48 characters"]);
    }
}
