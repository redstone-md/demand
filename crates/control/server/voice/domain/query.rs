//! ServerQuery's text: `key=value` pairs split by spaces, rows split by `|`, special characters escaped.

use std::collections::HashMap;
use std::fmt::{Display, Write};

const ESCAPES: [(char, char); 6] = [('\\', '\\'), ('/', '/'), (' ', 's'), ('|', 'p'), ('\n', 'n'), ('\t', 't')];

/// One command with its arguments.
#[derive(Clone, Debug)]
pub struct Command(String);

impl Command {
    pub fn new(name: &str) -> Self {
        Self(name.to_owned())
    }

    pub fn with(mut self, key: &str, value: impl Display) -> Self {
        let _ = write!(self.0, " {key}={}", escape(&value.to_string()));
        self
    }

    /// An option such as `-topic`.
    pub fn option(mut self, name: &str) -> Self {
        let _ = write!(self.0, " -{name}");
        self
    }

    pub fn into_line(self) -> String {
        self.0
    }
}

/// `text` as a value. Control characters other than line breaks and tabs are left out.
fn escape(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for char in text.chars() {
        match ESCAPES.iter().find(|(plain, _)| *plain == char) {
            Some((_, code)) => escaped.extend(['\\', *code]),
            None if char.is_control() => {}
            None => escaped.push(char),
        }
    }
    escaped
}

fn unescape(text: &str) -> String {
    let mut plain = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(char) = chars.next() {
        if char != '\\' {
            plain.push(char);
            continue;
        }
        let Some(code) = chars.next() else { break };
        match ESCAPES.iter().find(|(_, known)| *known == code) {
            Some((char, _)) => plain.push(*char),
            // Bells, form feeds and the like, which nothing shows.
            None => {}
        }
    }
    plain
}

/// One row of an answer.
#[derive(Debug, Default)]
pub struct Row(HashMap<String, String>);

impl Row {
    pub fn text(&self, key: &str) -> String {
        self.0.get(key).cloned().unwrap_or_default()
    }

    pub fn number(&self, key: &str) -> Option<u32> {
        self.0.get(key)?.parse().ok()
    }

    pub fn flag(&self, key: &str) -> bool {
        self.0.get(key).is_some_and(|value| value == "1")
    }
}

/// The rows of an answer; an empty one has none.
pub fn rows(answer: &str) -> Vec<Row> {
    if answer.is_empty() {
        return Vec::new();
    }
    let pair = |pair: &str| {
        let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
        (key.to_owned(), unescape(value))
    };
    answer.split('|').map(|row| Row(row.split(' ').map(pair).collect())).collect()
}
