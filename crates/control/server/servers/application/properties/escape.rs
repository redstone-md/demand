//! Escapes of the Java `.properties` format, as `java.util.Properties` reads them.

/// Whitespace that separates a key from its value and is dropped at the start of a line.
pub(super) fn is_blank(char: char) -> bool {
    matches!(char, ' ' | '\t' | '\x0c')
}

/// The text of a key or value with its escapes resolved: `\t \n \r \f`, `\uXXXX` (surrogate pairs too),
/// and a backslash before any other character yields that character. A malformed `\u` stays as written.
pub(super) fn unescape(text: &str) -> String {
    let mut units: Vec<u16> = Vec::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(char) = chars.next() {
        if char != '\\' {
            push(&mut units, char);
            continue;
        }
        match chars.next() {
            Some('t') => push(&mut units, '\t'),
            Some('n') => push(&mut units, '\n'),
            Some('r') => push(&mut units, '\r'),
            Some('f') => push(&mut units, '\x0c'),
            Some('u') => {
                let hex: String = chars.clone().take(4).collect();
                match u16::from_str_radix(&hex, 16) {
                    Ok(unit) if hex.len() == 4 && hex.chars().all(|c| c.is_ascii_hexdigit()) => {
                        units.push(unit);
                        for _ in 0..4 {
                            chars.next();
                        }
                    }
                    // Java's reader refuses a malformed escape; it is shown as written.
                    _ => {
                        push(&mut units, '\\');
                        push(&mut units, 'u');
                    }
                }
            }
            Some(other) => push(&mut units, other),
            None => {}
        }
    }
    String::from_utf16_lossy(&units)
}

fn push(units: &mut Vec<u16>, char: char) {
    let mut buffer = [0u16; 2];
    units.extend_from_slice(char.encode_utf16(&mut buffer));
}

/// A key as it is written: separators, whitespace and a leading comment mark are escaped.
pub(super) fn escape_key(key: &str) -> String {
    let mut out = String::with_capacity(key.len());
    for (index, char) in key.chars().enumerate() {
        match char {
            ' ' | '=' | ':' => {
                out.push('\\');
                out.push(char);
            }
            '#' | '!' if index == 0 => {
                out.push('\\');
                out.push(char);
            }
            _ => push_escaped(&mut out, char),
        }
    }
    out
}

/// A value as it is written: a leading space is escaped so it survives the reader's trimming.
pub(super) fn escape_value(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for (index, char) in value.chars().enumerate() {
        if char == ' ' && index == 0 {
            out.push_str("\\ ");
        } else {
            push_escaped(&mut out, char);
        }
    }
    out
}

/// Control characters and backslashes escaped; everything outside ASCII as `\uXXXX`, so servers that
/// read the file as ISO-8859-1 get `§` and other characters right too.
fn push_escaped(out: &mut String, char: char) {
    match char {
        '\\' => out.push_str("\\\\"),
        '\t' => out.push_str("\\t"),
        '\n' => out.push_str("\\n"),
        '\r' => out.push_str("\\r"),
        '\x0c' => out.push_str("\\f"),
        ' '..='~' => out.push(char),
        _ => {
            let mut buffer = [0u16; 2];
            for unit in char.encode_utf16(&mut buffer) {
                out.push_str(&format!("\\u{unit:04X}"));
            }
        }
    }
}
