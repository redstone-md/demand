//! The JSON settings of a Rust plugin as fields of a form, and changes to them put back into the file.
//!
//! The browser gets every value as text: JavaScript would round the 17 digits of a Steam id kept as a number.

use serde_json::{Number, Value};
use voltrs::prelude::*;

/// Deeper values are left to the text editor.
const MAX_DEPTH: usize = 12;

#[model]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum SettingKind {
    /// Holds the fields whose path starts with its own.
    Group,
    /// As a group, but a list: the keys in it are places from 0.
    Rows,
    Switch,
    /// A whole number: a plugin that expects one drops its settings over a fraction.
    Integer,
    Number,
    Text,
    /// Texts or numbers, one a line.
    List,
}

/// One value of the file, in the file's order.
#[model]
#[derive(Clone, Debug, PartialEq)]
pub struct SettingField {
    /// Keys from the top; places in a list are numbers from 0.
    pub path: Vec<String>,
    pub kind: SettingKind,
    /// The value as text; the lines of a list; empty for a group.
    pub value: String,
}

#[model]
#[derive(Clone, Debug)]
pub struct SettingChange {
    pub path: Vec<String>,
    pub value: String,
}

/// The fields of the settings in `text`; `None` when it is not a JSON object.
pub fn fields(text: &str) -> Option<Vec<SettingField>> {
    let Value::Object(map) = parse(text)? else { return None };
    let mut found = Vec::new();
    for (key, value) in &map {
        collect(&mut vec![key.clone()], value, &mut found);
    }
    Some(found)
}

/// The file with `changes` applied, laid out the way Rust's plugins write it.
pub fn patched(text: &str, changes: &[SettingChange]) -> Result<String> {
    let mut root = parse(text).ok_or_else(|| Error::bad_request("These settings are not valid JSON."))?;
    for change in changes {
        let mut place = &mut root;
        for key in &change.path {
            place = match place {
                Value::Object(map) => map.get_mut(key),
                Value::Array(list) => key.parse::<usize>().ok().and_then(|index| list.get_mut(index)),
                _ => None,
            }
            .ok_or_else(|| Error::bad_request("The settings changed meanwhile. Load them again."))?;
        }
        let name = change.path.last().map(String::as_str).unwrap_or_default();
        *place = changed(place, &change.value)
            .ok_or_else(|| Error::bad_request(format!("“{}” does not fit the setting “{name}”.", change.value)))?;
    }
    serde_json::to_string_pretty(&root).map_err(|_| Error::bad_request("These settings are not valid JSON."))
}

/// Some editors on Windows put a byte order mark first.
fn parse(text: &str) -> Option<Value> {
    serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()
}

fn collect(path: &mut Vec<String>, value: &Value, found: &mut Vec<SettingField>) {
    let kind = kind_of(value);
    let shown = match value {
        Value::Array(items) if kind == SettingKind::List => items.iter().map(plain).collect::<Vec<_>>().join("\n"),
        Value::Object(_) | Value::Array(_) => String::new(),
        other => plain(other),
    };
    found.push(SettingField { path: path.clone(), kind, value: shown });
    if path.len() >= MAX_DEPTH {
        return;
    }
    let mut inside = |key: String, value: &Value| {
        path.push(key);
        collect(path, value, found);
        path.pop();
    };
    match value {
        Value::Object(map) => map.iter().for_each(|(key, value)| inside(key.clone(), value)),
        Value::Array(items) if kind == SettingKind::Rows => {
            items.iter().enumerate().for_each(|(index, value)| inside(index.to_string(), value));
        }
        _ => {}
    }
}

fn kind_of(value: &Value) -> SettingKind {
    match value {
        Value::Object(_) => SettingKind::Group,
        // A text with a line break would turn into two on the way back.
        Value::Array(items) => {
            let line = |item: &Value| match item {
                Value::String(text) => !text.contains(['\n', '\r']) && !text.trim().is_empty(),
                Value::Number(_) => true,
                _ => false,
            };
            let numbers = items.iter().filter(|item| item.is_number()).count();
            let same = numbers == 0 || numbers == items.len();
            if same && items.iter().all(line) { SettingKind::List } else { SettingKind::Rows }
        }
        Value::Bool(_) => SettingKind::Switch,
        Value::Number(number) if number.is_f64() => SettingKind::Number,
        Value::Number(_) => SettingKind::Integer,
        Value::String(_) | Value::Null => SettingKind::Text,
    }
}

fn plain(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

/// `text` as a value of the same type as `old`.
fn changed(old: &Value, text: &str) -> Option<Value> {
    match kind_of(old) {
        SettingKind::Group | SettingKind::Rows => None,
        SettingKind::Switch => text.parse().ok().map(Value::Bool),
        SettingKind::Integer | SettingKind::Number => number(old, text),
        SettingKind::Text => Some(Value::String(text.to_owned())),
        SettingKind::List => {
            let lines = text.lines().filter(|line| !line.trim().is_empty());
            let Value::Array(items) = old else { return None };
            // A list may hold both: a whole number stays whole, for a Steam id does not fit a fraction.
            let whole = items.iter().find(|item| item.is_number() && !item.is_f64());
            let fraction = items.iter().find(|item| item.is_f64());
            if whole.or(fraction).is_none() {
                Some(lines.map(|line| Value::String(line.to_owned())).collect())
            } else {
                let like = |old: Option<&Value>, line: &str| old.and_then(|old| number(old, line));
                lines.map(|line| like(whole, line).or_else(|| like(fraction, line))).collect::<Option<_>>()
            }
            .map(Value::Array)
        }
    }
}

fn number(old: &Value, text: &str) -> Option<Value> {
    let text = text.trim();
    if old.is_f64() {
        return text.replace(',', ".").parse().ok().and_then(Number::from_f64).map(Value::Number);
    }
    text.parse::<i64>().map(Number::from).or_else(|_| text.parse::<u64>().map(Number::from)).ok().map(Value::Number)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = r#"{
  "Zed": 1.0,
  "Admins": [
    76561198000000001
  ],
  "UI": {
    "Color": "1 1 1",
    "Enabled": true
  },
  "Kits": [
    {
      "Cooldown": 60
    }
  ]
}"#;

    fn change(path: &[&str], value: &str) -> SettingChange {
        SettingChange { path: path.iter().map(|part| (*part).to_owned()).collect(), value: value.into() }
    }

    #[test]
    fn a_change_keeps_the_types_order_and_the_rest_of_the_file() {
        let shown = fields(FILE).unwrap();
        assert_eq!(shown[1].value, "76561198000000001");
        assert_eq!(shown.last().unwrap().path, ["Kits", "0", "Cooldown"]);
        let changes = [
            change(&["Zed"], "2"),
            change(&["Admins"], "76561198000000001\n 76561198000000002 \n"),
            change(&["UI", "Enabled"], "false"),
            change(&["Kits", "0", "Cooldown"], "90"),
        ];
        let expected = FILE
            .replace("1.0", "2.0")
            .replace("76561198000000001", "76561198000000001,\n    76561198000000002")
            .replace("true", "false")
            .replace("60", "90");
        assert_eq!(patched(FILE, &changes).unwrap(), expected);
        assert_eq!(patched(FILE, &[]).unwrap(), FILE);
    }

    #[test]
    fn a_list_keeps_what_was_not_changed_in_it() {
        let file = r#"{"Mixed":[76561198000000001,0.5],"Texts":["  [Kits] "]}"#;
        let changes = [change(&["Mixed"], "76561198000000001\n0.6"), change(&["Texts"], "  [Kits] \nWelcome")];
        let saved: Value = serde_json::from_str(&patched(file, &changes).unwrap()).unwrap();
        assert_eq!(saved.to_string(), r#"{"Mixed":[76561198000000001,0.6],"Texts":["  [Kits] ","Welcome"]}"#);
    }

    #[test]
    fn a_value_of_another_type_is_refused() {
        for (path, value) in [(&["Kits", "0", "Cooldown"][..], "1.5"), (&["UI", "Enabled"], "yes"), (&["UI"], "x")] {
            assert!(patched(FILE, &[change(path, value)]).is_err(), "{path:?} took {value}");
        }
        assert!(patched(FILE, &[change(&["Gone"], "1")]).is_err());
        assert!(fields("[1]").is_none() && fields("{ // note\n }").is_none());
    }
}
