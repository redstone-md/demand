//! Copies of egg files under a new identity, for eggs an instance changes without touching the original.

use serde_json::Value;
use uuid::Uuid;

use crate::error::EggError;
use crate::model::Egg;

/// The egg file `source` with its `uuid` set to `id` and, when given, its `name` replaced, as pretty JSON.
///
/// The update URL is dropped so the copy never follows the original upstream. The result is parsed
/// again, so an error means the source was not a usable egg.
pub fn with_identity(source: &str, id: Uuid, name: Option<&str>) -> Result<String, EggError> {
    let mut document = crate::raw::document(source)?;
    let Value::Object(fields) = &mut document else {
        return Err(EggError::Syntax("the egg is not a mapping".into()));
    };
    fields.insert("uuid".into(), Value::String(id.to_string()));
    if let Some(name) = name {
        fields.insert("name".into(), Value::String(name.to_owned()));
    }
    if let Some(Value::Object(meta)) = fields.get_mut("meta") {
        meta.remove("update_url");
    }
    let json = serde_json::to_string_pretty(&document).map_err(|error| EggError::Syntax(error.to_string()))?;
    Egg::parse(&json)?;
    Ok(json)
}
