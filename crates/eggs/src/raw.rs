//! The egg files as written by Pterodactyl and Pelican.
//!
//! Field types drift between formats and exporters: lists come as `{}` or `""` when empty,
//! `config.*` is a JSON string except in PLCN_v3 YAML, defaults may be numbers or booleans.
//! Such fields stay [`Value`] here and are normalised once, in `convert`.

use serde::Deserialize;
use serde_json::Value;

use crate::error::EggError;

#[derive(Debug, Deserialize)]
pub(crate) struct RawEgg {
    pub meta: RawMeta,
    #[serde(default)]
    pub uuid: Option<String>,
    pub name: String,
    #[serde(default)]
    pub author: Value,
    #[serde(default)]
    pub description: Value,
    #[serde(default)]
    pub tags: Value,
    #[serde(default)]
    pub features: Value,
    #[serde(default)]
    pub docker_images: Value,
    /// PTDL_v1 only: a list, or a single one under `image`.
    #[serde(default, alias = "image")]
    pub images: Value,
    #[serde(default)]
    pub file_denylist: Value,
    #[serde(default)]
    pub startup: Option<String>,
    #[serde(default)]
    pub startup_commands: Value,
    #[serde(default)]
    pub config: RawConfig,
    #[serde(default)]
    pub scripts: Option<RawScripts>,
    #[serde(default)]
    pub variables: Vec<RawVariable>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct RawMeta {
    pub version: String,
    #[serde(default)]
    pub update_url: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
pub(crate) struct RawConfig {
    #[serde(default)]
    pub files: Value,
    #[serde(default)]
    pub startup: Value,
    #[serde(default)]
    pub stop: Option<String>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct RawScripts {
    #[serde(default)]
    pub installation: Option<RawInstallation>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct RawInstallation {
    #[serde(default)]
    pub script: Option<String>,
    #[serde(default)]
    pub container: Option<String>,
    #[serde(default)]
    pub entrypoint: Option<String>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct RawVariable {
    pub name: String,
    #[serde(default)]
    pub description: Value,
    pub env_variable: String,
    #[serde(default)]
    pub default_value: Value,
    #[serde(default)]
    pub user_viewable: Value,
    #[serde(default)]
    pub user_editable: Value,
    #[serde(default)]
    pub rules: Value,
    #[serde(default)]
    pub sort: Option<i64>,
}

/// Reads JSON when the text looks like a JSON object, YAML otherwise. A `{` may also open a
/// YAML flow mapping, so JSON that fails falls back to YAML and reports the JSON error if both fail.
pub(crate) fn read(text: &str) -> Result<RawEgg, EggError> {
    serde_json::from_value(document(text)?).map_err(|error| EggError::Syntax(error.to_string()))
}

/// The egg file as an untyped document.
pub(crate) fn document(text: &str) -> Result<Value, EggError> {
    let yaml = || serde_saphyr::from_str(text).map_err(|error| EggError::Syntax(error.to_string()));
    if !text.trim_start().starts_with('{') {
        return yaml();
    }
    serde_json::from_str(text).or_else(|json| yaml().map_err(|_| EggError::Syntax(json.to_string())))
}

/// A `config.*` entry: a JSON document in a string, or already a map.
pub(crate) fn embedded(value: &Value, field: &'static str) -> Result<Value, EggError> {
    match value {
        Value::String(text) if text.trim().is_empty() => Ok(Value::Null),
        Value::String(text) => serde_json::from_str(text).map_err(|error| EggError::invalid(field, error.to_string())),
        other => Ok(other.clone()),
    }
}

/// Text of a scalar; `null` and containers become empty.
pub(crate) fn text(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Number(number) => number.to_string(),
        Value::Bool(flag) => flag.to_string(),
        _ => String::new(),
    }
}

/// A list of strings; an empty map, an empty string or `null` is an empty list.
pub(crate) fn strings(value: &Value) -> Vec<String> {
    match value {
        Value::Array(items) => items.iter().map(text).filter(|item| !item.is_empty()).collect(),
        Value::String(item) if !item.is_empty() => vec![item.clone()],
        _ => Vec::new(),
    }
}

/// A boolean written as `true`, `1` or `"1"`.
pub(crate) fn flag(value: &Value, default: bool) -> bool {
    match value {
        Value::Bool(flag) => *flag,
        Value::Number(number) => number.as_i64() != Some(0),
        Value::String(text) => matches!(text.as_str(), "1" | "true"),
        _ => default,
    }
}
