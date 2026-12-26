//! Turns a [`RawEgg`] of any format into an [`Egg`].

use serde_json::{Map, Value};

use crate::error::EggError;
use crate::identity;
use crate::model::{ConfigFile, Egg, Format, Image, Install, Parser, StartupCommand, Stop, Variable};
use crate::raw::{self, RawEgg, RawVariable, embedded, flag, strings, text};

/// Label of the single start command of formats before PLCN_v3, as Pelican names it on upgrade.
const DEFAULT_STARTUP: &str = "Default";

impl Egg {
    /// Parses an egg file in any supported format, JSON or YAML.
    pub fn parse(source: &str) -> Result<Self, EggError> {
        Self::try_from(raw::read(source)?)
    }
}

impl TryFrom<RawEgg> for Egg {
    type Error = EggError;

    fn try_from(raw: RawEgg) -> Result<Self, EggError> {
        let format = Format::from_version(&raw.meta.version).ok_or(EggError::UnsupportedFormat(raw.meta.version))?;
        let author = text(&raw.author);
        let update_url = raw.meta.update_url.filter(|url| !url.trim().is_empty());
        let startup = startup(raw.startup, &raw.startup_commands)?;
        let stop = raw.config.stop.as_deref().map(str::trim).filter(|stop| !stop.is_empty());
        let (images, arm_image) =
            split_arm(images(if raw.docker_images.is_null() { &raw.images } else { &raw.docker_images }));
        Ok(Self {
            id: identity::resolve(raw.uuid.as_deref(), update_url.as_deref(), &raw.name, &author),
            format,
            description: text(&raw.description),
            tags: strings(&raw.tags),
            features: strings(&raw.features),
            images,
            arm_image,
            startup,
            variables: raw.variables.iter().map(variable).collect(),
            files: files(&embedded(&raw.config.files, "config.files")?)?,
            done: done(&embedded(&raw.config.startup, "config.startup")?),
            stop: Stop::parse(stop.ok_or_else(|| EggError::invalid("config.stop", "missing"))?),
            install: raw.scripts.and_then(|scripts| scripts.installation).and_then(|install| {
                // Without an image there is no installer to run; the egg then starts from its data as is.
                let script = install.script.filter(|script| !script.trim().is_empty())?;
                Some(Install {
                    image: install.container.filter(|image| !image.trim().is_empty())?,
                    entrypoint: install.entrypoint.unwrap_or_else(|| "bash".to_owned()),
                    script: script.replace("\r\n", "\n"),
                })
            }),
            file_denylist: strings(&raw.file_denylist),
            name: raw.name,
            author,
            update_url,
        })
    }
}

/// Named commands of PLCN_v3, else the single `startup`; blank entries are dropped so the
/// first command, the default, is always runnable.
fn startup(single: Option<String>, named: &Value) -> Result<Vec<StartupCommand>, EggError> {
    let named: Vec<StartupCommand> = match named {
        Value::Object(map) => map
            .iter()
            .map(|(label, command)| StartupCommand { label: label.clone(), command: text(command) })
            .filter(|command| !command.command.trim().is_empty())
            .collect(),
        _ => Vec::new(),
    };
    if !named.is_empty() {
        return Ok(named);
    }
    match single.filter(|command| !command.trim().is_empty()) {
        Some(command) => Ok(vec![StartupCommand { label: DEFAULT_STARTUP.to_owned(), command }]),
        None => Err(EggError::invalid("startup", "no start command")),
    }
}

fn images(value: &Value) -> Vec<Image> {
    match value {
        Value::Object(map) => {
            map.iter().map(|(label, reference)| Image { label: label.clone(), reference: text(reference) }).collect()
        }
        _ => strings(value).into_iter().map(|reference| Image { label: reference.clone(), reference }).collect(),
    }
}

/// Takes the box64 image, which exists for ARM only, out of the images an egg offers beside it.
fn split_arm(images: Vec<Image>) -> (Vec<Image>, Option<String>) {
    let (arm, rest): (Vec<_>, Vec<_>) = images.into_iter().partition(|image| image.reference.ends_with(":box64"));
    if rest.is_empty() { (arm, None) } else { (rest, arm.into_iter().next().map(|image| image.reference)) }
}

fn variable(raw: &RawVariable) -> Variable {
    let rules = match &raw.rules {
        Value::String(rules) => crate::rules::split(rules),
        other => strings(other),
    };
    Variable {
        name: raw.name.clone(),
        description: text(&raw.description),
        env: raw.env_variable.clone(),
        default: text(&raw.default_value),
        viewable: flag(&raw.user_viewable, true),
        editable: flag(&raw.user_editable, true),
        rules,
        sort: raw.sort,
    }
}

fn files(value: &Value) -> Result<Vec<ConfigFile>, EggError> {
    let Value::Object(map) = value else { return Ok(Vec::new()) };
    map.iter()
        .map(|(path, spec)| {
            let name = spec.get("parser").and_then(Value::as_str).unwrap_or("file");
            let parser = Parser::from_name(name)
                .ok_or_else(|| EggError::invalid("config.files", format!("unknown parser {name:?} for {path}")))?;
            let find = spec.get("find").and_then(Value::as_object).cloned().unwrap_or_else(Map::new);
            Ok(ConfigFile { path: path.clone(), parser, find })
        })
        .collect()
}

fn done(value: &Value) -> Vec<String> {
    value.get("done").map(strings).unwrap_or_default()
}
