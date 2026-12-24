//! Edits INI files in place: comments, order and everything the patch does not name stay.

use demand_protocol::v1::FilePatch;

/// The section, if any, and the key of `Section.key` or `[Section.with.dots].key`.
fn split(name: &str) -> (Option<&str>, &str) {
    if let Some((section, key)) = name.strip_prefix('[').and_then(|rest| rest.split_once("].")) {
        return (Some(section), key);
    }
    match name.split_once('.') {
        Some((section, key)) => (Some(section), key),
        None => (None, name),
    }
}

fn header(line: &str) -> Option<&str> {
    let (section, rest) = line.trim_start().strip_prefix('[')?.split_once(']')?;
    let rest = rest.trim_start();
    (rest.is_empty() || rest.starts_with([';', '#'])).then(|| section.trim())
}

/// Sets each key in its section, adding what the file lacks.
pub fn apply(text: &str, patch: &FilePatch) -> String {
    let ending = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let mut names: Vec<&String> = patch.values.keys().collect();
    names.sort();
    for name in names {
        // One value is one line, whatever its owner typed.
        set(&mut lines, name, &patch.values[name].replace(['\r', '\n'], " "));
    }
    lines.join(ending) + ending
}

fn set(lines: &mut Vec<String>, name: &str, value: &str) {
    let (section, key) = split(name);
    let start = match section {
        None => 0,
        Some(section) => match lines.iter().position(|line| header(line) == Some(section)) {
            Some(at) => at + 1,
            None => {
                if lines.last().is_some_and(|line| !line.trim().is_empty()) {
                    lines.push(String::new());
                }
                lines.push(format!("[{section}]"));
                lines.len()
            }
        },
    };
    let end = (start..lines.len()).find(|at| header(&lines[*at]).is_some()).unwrap_or(lines.len());
    for line in &mut lines[start..end] {
        let Some((existing, old)) = line.split_once('=') else { continue };
        if existing.trim() == key {
            let space = if old.starts_with(' ') { " " } else { "" };
            *line = format!("{existing}={space}{value}");
            return;
        }
    }
    let last = (start..end).rev().find(|at| !lines[*at].trim().is_empty()).map_or(start, |at| at + 1);
    lines.insert(last, format!("{key}={value}"));
}

#[cfg(test)]
mod tests {
    use super::super::tests::patch;
    use super::*;

    #[test]
    fn only_the_named_keys_of_their_sections_change() {
        let text = "; port=1\nport=64738\n\n[NETWORK]\nname = old\n\n[ SHARD ] ; x\nname = Master\n";
        let values = [
            ("port", "5000"),
            ("NETWORK.name", "Fun = 1"),
            ("NETWORK.pause", "true"),
            ("SHARD.name", "Main"),
            ("[/Script/A.B].Max", "8"),
        ];
        let expected = "; port=1\nport=5000\n\n[NETWORK]\nname = Fun = 1\npause=true\n\n[ SHARD ] ; x\nname = Main\n\n\
            [/Script/A.B]\nMax=8\n";
        assert_eq!(apply(text, &patch("ini", &values)), expected);
        assert_eq!(apply("", &patch("ini", &[("A.b", "1\n[C]")])), "[A]\nb=1 [C]\n");
    }
}
