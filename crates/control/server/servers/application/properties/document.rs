//! A `server.properties` file as text: read like `java.util.Properties`, written back with the
//! smallest change, so comments, blank lines, order and the spelling of untouched entries survive.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use super::escape::{escape_key, escape_value, is_blank, unescape};

/// One logical line: a comment, a blank line, or an entry that may span several physical lines.
struct Item {
    /// The exact text, without its final line ending.
    text: String,
    /// The final line ending as written; empty on a last line without one.
    ending: String,
    entry: Option<(String, String)>,
}

/// The parsed file, ready to read values from and to apply changes to.
pub struct PropertiesDocument {
    items: Vec<Item>,
    /// `\r\n` when the file used it, else `\n`.
    eol: &'static str,
    /// Whether the last line ended with a line break; an empty file counts as ending with one.
    trailing_newline: bool,
}

/// Physical lines with their endings: `\n`, `\r\n` or a lone `\r`, as the Java reader splits them.
fn physical_lines(text: &str) -> Vec<(&str, &str)> {
    let mut lines = Vec::new();
    let bytes = text.as_bytes();
    let (mut start, mut index) = (0, 0);
    while index < bytes.len() {
        let width = match bytes[index] {
            b'\n' => 1,
            b'\r' if bytes.get(index + 1) == Some(&b'\n') => 2,
            b'\r' => 1,
            _ => 0,
        };
        if width == 0 {
            index += 1;
            continue;
        }
        lines.push((&text[start..index], &text[index..index + width]));
        index += width;
        start = index;
    }
    if start < text.len() {
        lines.push((&text[start..], ""));
    }
    lines
}

/// A line that continues on the next one ends with an odd number of backslashes.
fn continues(line: &str) -> bool {
    line.chars().rev().take_while(|char| *char == '\\').count() % 2 == 1
}

/// The key and value of one logical line, its continuations already joined.
fn split_entry(line: &str) -> (String, String) {
    let chars: Vec<char> = line.chars().collect();
    let mut end = 0;
    while end < chars.len() {
        match chars[end] {
            '\\' => end += 2,
            '=' | ':' => break,
            char if is_blank(char) => break,
            _ => end += 1,
        }
    }
    let end = end.min(chars.len());
    let key: String = chars[..end].iter().collect();
    let mut rest = end;
    while rest < chars.len() && is_blank(chars[rest]) {
        rest += 1;
    }
    if rest < chars.len() && matches!(chars[rest], '=' | ':') {
        rest += 1;
        while rest < chars.len() && is_blank(chars[rest]) {
            rest += 1;
        }
    }
    let value: String = chars[rest..].iter().collect();
    (unescape(&key), unescape(&value))
}

impl PropertiesDocument {
    pub fn parse(text: &str) -> Self {
        let eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
        let trailing_newline = text.is_empty() || text.ends_with(['\n', '\r']);
        let lines = physical_lines(text);
        let mut items = Vec::new();
        let mut index = 0;
        while index < lines.len() {
            let (line, ending) = lines[index];
            index += 1;
            let content = line.trim_start_matches(is_blank);
            if content.is_empty() || content.starts_with(['#', '!']) {
                items.push(Item { text: line.to_owned(), ending: ending.to_owned(), entry: None });
                continue;
            }
            let (mut raw, mut last_ending) = (line.to_owned(), ending.to_owned());
            let mut logical = content.to_owned();
            while continues(&logical) && index < lines.len() {
                logical.pop();
                let (next, next_ending) = lines[index];
                index += 1;
                raw.push_str(&last_ending);
                raw.push_str(next);
                last_ending = next_ending.to_owned();
                logical.push_str(next.trim_start_matches(is_blank));
            }
            if continues(&logical) {
                logical.pop();
            }
            items.push(Item { text: raw, ending: last_ending, entry: Some(split_entry(&logical)) });
        }
        Self { items, eol, trailing_newline }
    }

    /// The index of the last item of each key, the one the reader keeps.
    fn last_occurrences(&self) -> HashMap<&str, usize> {
        let mut last = HashMap::new();
        for (index, item) in self.items.iter().enumerate() {
            if let Some((key, _)) = &item.entry {
                last.insert(key.as_str(), index);
            }
        }
        last
    }

    /// Every key with its value, in file order of their last occurrence; the last duplicate wins.
    pub fn entries(&self) -> Vec<(String, String)> {
        let mut indexes: Vec<usize> = self.last_occurrences().into_values().collect();
        indexes.sort_unstable();
        indexes.into_iter().filter_map(|index| self.items[index].entry.clone()).collect()
    }

    /// The file with `changes` set and `removed` keys gone: a changed key is rewritten at its last
    /// occurrence, a new key is appended, a removed key loses every occurrence. Entries whose value
    /// stays the same keep their text byte for byte.
    pub fn apply(&self, changes: &BTreeMap<String, String>, removed: &BTreeSet<String>) -> String {
        let current: HashMap<String, String> = self.entries().into_iter().collect();
        let last = self.last_occurrences();
        let mut out = String::new();
        for (index, item) in self.items.iter().enumerate() {
            let ending = if item.ending.is_empty() { self.eol } else { item.ending.as_str() };
            let mut text = item.text.clone();
            if let Some((key, _)) = &item.entry {
                if removed.contains(key) {
                    continue;
                }
                let rewrite = changes.get(key).filter(|value| current.get(key) != Some(*value));
                if let Some(value) = rewrite.filter(|_| last.get(key.as_str()) == Some(&index)) {
                    text = format!("{}={}", escape_key(key), escape_value(value));
                }
            }
            out.push_str(&text);
            out.push_str(ending);
        }
        for (key, value) in changes {
            if !current.contains_key(key) && !removed.contains(key) {
                out.push_str(&format!("{}={}{}", escape_key(key), escape_value(value), self.eol));
            }
        }
        if !self.trailing_newline && out.ends_with(self.eol) {
            out.truncate(out.len() - self.eol.len());
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rewrites_only_what_changed_and_keeps_the_rest_of_the_file() {
        let text = "#Minecraft server properties\r\n\r\n! old note\r\nmotd = Hello\\\r\n    World\r\n\
                    level-type=minecraft\\:normal\r\npvp:true\r\nwhite-list=false\r\nwhite-list=true\r\n\
                    custom.key  keeps spacing\r\nview-distance=10";
        let document = PropertiesDocument::parse(text);
        let values: HashMap<_, _> = document.entries().into_iter().collect();
        assert_eq!(values["motd"], "HelloWorld");
        assert_eq!(values["level-type"], "minecraft:normal");
        assert_eq!(values["white-list"], "true");
        assert_eq!(values["custom.key"], "keeps spacing");

        let changes = BTreeMap::from([
            ("motd".to_owned(), "§aGreen\nsecond".to_owned()),
            ("pvp".to_owned(), "true".to_owned()),
            ("white-list".to_owned(), "false".to_owned()),
            ("new key".to_owned(), " spaced".to_owned()),
        ]);
        let removed = BTreeSet::from(["view-distance".to_owned()]);
        let written = document.apply(&changes, &removed);
        assert_eq!(
            written,
            "#Minecraft server properties\r\n\r\n! old note\r\nmotd=\\u00A7aGreen\\nsecond\r\n\
             level-type=minecraft\\:normal\r\npvp:true\r\nwhite-list=false\r\nwhite-list=false\r\n\
             custom.key  keeps spacing\r\nnew\\ key=\\ spaced"
        );
        let reread: HashMap<_, _> = PropertiesDocument::parse(&written).entries().into_iter().collect();
        assert_eq!(reread["motd"], "§aGreen\nsecond");
        assert_eq!(reread["new key"], " spaced");
        assert!(!reread.contains_key("view-distance"));
        assert_eq!(document.apply(&BTreeMap::new(), &BTreeSet::new()), text);
    }
}
