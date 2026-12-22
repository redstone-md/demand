//! The first line of a server's MOTD, cut out of the text component the server sends. Only text and its
//! style are copied; anything else a component can hold, such as click events, is dropped.

use serde_json::{Map, Value};

const MAX_CHARS: usize = 256;
const MAX_PARTS: usize = 128;
const MAX_DEPTH: usize = 8;
const MAX_COLOR: usize = 32;
const STYLES: [&str; 5] = ["bold", "italic", "underlined", "strikethrough", "obfuscated"];

/// The first line of `description` as a component; `None` when it is blank or no text.
pub fn first_line(description: &Value) -> Option<Value> {
    let mut cutter = Cutter { chars: MAX_CHARS, parts: MAX_PARTS, ended: false, visible: false };
    let line = cutter.component(description, 0)?;
    cutter.visible.then_some(Value::Object(line))
}

struct Cutter {
    chars: usize,
    parts: usize,
    /// The line break was reached.
    ended: bool,
    /// Anything but spaces was kept.
    visible: bool,
}

impl Cutter {
    fn component(&mut self, value: &Value, depth: usize) -> Option<Map<String, Value>> {
        if self.ended || self.parts == 0 || depth > MAX_DEPTH {
            return None;
        }
        self.parts -= 1;
        match value {
            Value::String(text) => Some(Map::from_iter([("text".to_owned(), self.text(text).into())])),
            // In a list the first part is the parent the others take their style from.
            Value::Array(parts) => {
                let (first, rest) = parts.split_first()?;
                let mut parent = self.component(first, depth + 1)?;
                self.children(&mut parent, rest, depth);
                Some(parent)
            }
            Value::Object(object) => {
                let text = self.text(object.get("text").and_then(Value::as_str).unwrap_or_default());
                let mut kept = Map::from_iter([("text".to_owned(), Value::from(text))]);
                if let Some(color) = object.get("color").and_then(Value::as_str).filter(|color| is_color(color)) {
                    kept.insert("color".into(), color.into());
                }
                for style in STYLES {
                    if let Some(Value::Bool(on)) = object.get(style) {
                        kept.insert(style.into(), (*on).into());
                    }
                }
                if let Some(Value::Array(extra)) = object.get("extra") {
                    self.children(&mut kept, extra, depth);
                }
                Some(kept)
            }
            _ => None,
        }
    }

    fn children(&mut self, parent: &mut Map<String, Value>, parts: &[Value], depth: usize) {
        let mut kept: Vec<Value> = match parent.remove("extra") {
            Some(Value::Array(already)) => already,
            _ => Vec::new(),
        };
        for part in parts {
            if self.ended {
                break;
            }
            kept.extend(self.component(part, depth + 1).map(Value::Object));
        }
        if !kept.is_empty() {
            parent.insert("extra".into(), kept.into());
        }
    }

    fn text(&mut self, text: &str) -> String {
        let line = text.split('\n').next().unwrap_or_default();
        self.ended = line.len() < text.len();
        let kept: String = line.chars().filter(|c| !c.is_control()).take(self.chars).collect();
        self.chars -= kept.chars().count();
        self.visible |= !kept.trim().is_empty();
        kept
    }
}

/// A named colour such as `dark_aqua`, or `#rrggbb`.
fn is_color(color: &str) -> bool {
    color.len() <= MAX_COLOR && color.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'#' | b'_'))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn cuts_the_first_line_out_of_every_form_of_a_motd() {
        assert_eq!(
            first_line(&json!("\u{a7}bOcean\u{a7}lBlock\nJoin us")),
            Some(json!({ "text": "\u{a7}bOcean\u{a7}lBlock" }))
        );
        let nested = json!({
            "text": "", "bold": true, "clickEvent": { "action": "open_url", "value": "https://evil.example" },
            "extra": [{ "text": "Ocean", "color": "#00aaff" }, "Block\nhidden", { "text": "second line" }],
        });
        let expected = json!({
            "text": "", "bold": true, "extra": [{ "text": "Ocean", "color": "#00aaff" }, { "text": "Block" }],
        });
        assert_eq!(first_line(&nested), Some(expected));
        assert_eq!(
            first_line(&json!([{ "text": "a", "color": "red" }, "b"])),
            Some(json!({ "text": "a", "color": "red", "extra": [{ "text": "b" }] }))
        );
    }

    #[test]
    fn blank_huge_and_deep_descriptions_stay_harmless() {
        assert_eq!(first_line(&json!("  \nsecond")), None);
        assert_eq!(first_line(&json!(null)), None);
        let long = first_line(&json!("x".repeat(100_000))).unwrap();
        assert_eq!(long["text"].as_str().unwrap().len(), MAX_CHARS);
        let deep = (0..100).fold(json!("deep"), |inner, _| json!({ "text": "a", "extra": [inner] }));
        assert_eq!(first_line(&deep).unwrap().to_string().matches("extra").count(), MAX_DEPTH);
    }
}
