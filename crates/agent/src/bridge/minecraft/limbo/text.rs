//! Text components as the game reads them since 1.20.3: NBT with a nameless root.

use serde_json::Value;

const COMPOUND: u8 = 10;
const LIST: u8 = 9;
const STRING: u8 = 8;
const BYTE: u8 = 1;

/// Encodes a component of strings, flags, lists of components and nested components; anything else in it is
/// left out.
pub fn nbt(component: &Value) -> Vec<u8> {
    let mut out = vec![COMPOUND];
    compound(component, &mut out);
    out
}

fn compound(value: &Value, out: &mut Vec<u8>) {
    for (name, value) in value.as_object().into_iter().flatten() {
        let kind = match value {
            Value::String(_) => STRING,
            Value::Bool(_) => BYTE,
            Value::Array(_) => LIST,
            Value::Object(_) => COMPOUND,
            _ => continue,
        };
        out.push(kind);
        string(name, out);
        match value {
            Value::String(text) => string(text, out),
            Value::Bool(on) => out.push(u8::from(*on)),
            Value::Array(items) => {
                let items: Vec<&Value> = items.iter().filter(|item| item.is_object()).collect();
                out.push(COMPOUND);
                out.extend((items.len() as i32).to_be_bytes());
                items.into_iter().for_each(|item| compound(item, out));
            }
            other => compound(other, out),
        }
    }
    out.push(0);
}

/// NBT keeps characters outside the basic plane as two surrogates of three bytes each, and no zero byte.
fn string(text: &str, out: &mut Vec<u8>) {
    let mut bytes = Vec::with_capacity(text.len());
    for unit in text.encode_utf16() {
        match unit {
            1..=0x7f => bytes.push(unit as u8),
            0 | 0x80..=0x7ff => bytes.extend([0xc0 | (unit >> 6) as u8, 0x80 | (unit & 0x3f) as u8]),
            _ => bytes.extend([0xe0 | (unit >> 12) as u8, 0x80 | (unit >> 6 & 0x3f) as u8, 0x80 | (unit & 0x3f) as u8]),
        }
    }
    bytes.truncate(usize::from(u16::MAX));
    out.extend((bytes.len() as u16).to_be_bytes());
    out.extend(bytes);
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_component_becomes_nameless_nbt() {
        let bytes = nbt(&json!({ "bold": true, "extra": [{ "text": "й" }], "text": "" }));
        let mut expected = b"\x0a\x01\x00\x04bold\x01\x09\x00\x05extra\x0a\x00\x00\x00\x01".to_vec();
        expected.extend(b"\x08\x00\x04text\x00\x02\xd0\xb9\x00\x08\x00\x04text\x00\x00\x00");
        assert_eq!(bytes, expected);
    }
}
