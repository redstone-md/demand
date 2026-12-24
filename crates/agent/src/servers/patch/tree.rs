//! Sets values in JSON and YAML files. Order stays; comments of a YAML file are lost, as with Wings.

use demand_protocol::v1::FilePatch;
use serde_json::{Number, Value};

/// Sets each path, such as `game.name` or `listeners[0].port`, and adds keys that are missing in objects.
pub fn apply(root: &mut Value, patch: &FilePatch) {
    let mut names: Vec<&String> = patch.values.keys().collect();
    names.sort();
    for name in names {
        let path = name.replace('[', ".").replace(']', "");
        set(root, &path.split('.').collect::<Vec<_>>(), &patch.values[name]);
    }
}

fn set(node: &mut Value, path: &[&str], text: &str) {
    let Some((step, rest)) = path.split_first() else { return };
    let child = match node {
        Value::Array(items) => step.parse().ok().and_then(|at: usize| items.get_mut(at)),
        Value::Object(map) => Some(map.entry(*step).or_insert(Value::Null)),
        _ => None,
    };
    let Some(child) = child else { return };
    if rest.is_empty() {
        if let Some(value) = shaped(child, step, text) {
            *child = value;
        }
        return;
    }
    if child.is_null() {
        *child = match rest[0].parse::<usize>() {
            Ok(at) => Value::Array(vec![Value::Null; usize::from(at == 0)]),
            Err(_) => Value::Object(Default::default()),
        };
    }
    set(child, rest, text);
}

/// `text` in the type the file has there; games refuse a number where they expect a text and the other way round.
fn shaped(old: &Value, key: &str, text: &str) -> Option<Value> {
    let number = || text.parse::<Number>().ok().map(Value::Number);
    let truth = || match text.to_ascii_lowercase().as_str() {
        "true" | "1" => Some(Value::Bool(true)),
        "false" | "0" => Some(Value::Bool(false)),
        _ => None,
    };
    match old {
        Value::String(_) => Some(text.into()),
        Value::Bool(_) => truth(),
        Value::Number(_) => number(),
        Value::Null if is_text(key) => Some(text.into()),
        Value::Null => number().or_else(|| truth().or(Some(text.into()))),
        Value::Array(_) | Value::Object(_) => None,
    }
}

/// Whether a key the file lacks holds a text even when the owner typed digits, such as the password `1234`.
fn is_text(key: &str) -> bool {
    let key = key.to_lowercase();
    ["name", "pass", "token", "descr", "key"].iter().any(|part| key.contains(part))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::super::tests::patch;
    use super::*;

    #[test]
    fn values_take_the_type_the_file_has() {
        let mut file = json!({"name": "a", "slots": 4, "public": false, "listeners": [{"host": "x"}], "tags": ["t"]});
        let values = [
            ("name", "7"),
            ("slots", "16"),
            ("public", "True"),
            ("listeners[0].host", "0.0.0.0:1"),
            ("listeners[1].host", "nowhere"),
            ("ports[0].udp", "5"),
            ("tags", "gone"),
            ("game.password", "1234"),
            ("game.port", "2001"),
        ];
        apply(&mut file, &patch("json", &values));
        let expected = json!({"name": "7", "slots": 16, "public": true, "listeners": [{"host": "0.0.0.0:1"}],
            "tags": ["t"], "game": {"password": "1234", "port": 2001}, "ports": [{"udp": 5}]});
        assert_eq!(file, expected);
    }
}
