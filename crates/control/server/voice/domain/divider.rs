//! Dividers: channels nobody can enter, whose names TeamSpeak draws as a heading or a line across the list. It
//! knows them by a prefix: `[cspacer3]Games` is centred, `[*spacer4]═` repeats its character.

use std::collections::HashSet;

/// Beyond this a heading does not fit into a channel's name with its prefix and ornament.
const MAX_ORNATE: usize = 14;
const LINE: &str = "═";

/// A divider as its owner names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Divider<'a> {
    Line,
    Heading(&'a str),
}

impl<'a> Divider<'a> {
    /// Nothing means a line.
    pub fn of(text: &'a str) -> Self {
        if text.trim().is_empty() { Self::Line } else { Self::Heading(text.trim()) }
    }

    /// The channel's name, different from all in `taken`: TeamSpeak wants names to be unique, so prefixes count.
    pub fn name(self, taken: &HashSet<String>) -> String {
        let free = |name: &dyn Fn(u32) -> String| {
            (1..).map(name).find(|name| !taken.contains(name)).expect("numbers do not run out")
        };
        match self {
            Self::Line => free(&|n| format!("[*spacer{n}]{LINE}")),
            Self::Heading(text) => {
                // Words alone get the ornament; whoever typed their own keeps it.
                let plain = text.chars().all(|char| char.is_alphanumeric() || char == ' ');
                let ornate = plain && text.chars().count() <= MAX_ORNATE;
                let text = if ornate { format!("━━━ ✦ {} ✦ ━━━", text.to_uppercase()) } else { text.to_owned() };
                free(&|n| format!("[cspacer{n}]{text}"))
            }
        }
    }

    /// What a channel's name says as a divider, empty for a line; `None` for a channel people can enter.
    pub fn read(name: &str) -> Option<String> {
        let (kind, text) = name.strip_prefix('[')?.split_once(']')?;
        let (align, number) = kind.split_once("spacer")?;
        if !matches!(align, "" | "l" | "c" | "r" | "*") || !number.chars().all(|char| char.is_ascii_alphanumeric()) {
            return None;
        }
        let line = align == "*" || matches!(text, "___" | "---" | "..." | "-.-" | "-..");
        Some(if line { String::new() } else { text.trim().to_owned() })
    }
}
