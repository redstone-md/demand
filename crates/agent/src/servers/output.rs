//! What each server printed lately, kept so a new gateway session can send it again.

use std::collections::{HashMap, VecDeque};

/// Lines kept per server.
const KEPT: usize = 500;
/// Longer lines are cut, so one runaway line cannot fill a message.
const LINE_CHARS: usize = 1000;

#[derive(Default)]
pub struct Output {
    servers: HashMap<String, Server>,
}

#[derive(Default)]
struct Server {
    lines: VecDeque<String>,
    /// The end of the last chunk when it did not end a line.
    partial: String,
}

impl Server {
    fn keep(&mut self, lines: Vec<String>) -> Vec<String> {
        for line in &lines {
            if self.lines.len() == KEPT {
                self.lines.pop_front();
            }
            self.lines.push_back(line.clone());
        }
        lines
    }
}

impl Output {
    /// Adds a chunk of console output and returns the lines it completed, without terminal colours.
    pub fn push(&mut self, id: &str, chunk: &str) -> Vec<String> {
        let server = self.servers.entry(id.to_owned()).or_default();
        server.partial.push_str(chunk);
        // Output without newlines must not grow without bound: past the limit it counts as a line.
        if !server.partial.contains('\n') && server.partial.len() > LINE_CHARS * 4 {
            server.partial.push('\n');
        }
        let Some(end) = server.partial.rfind('\n') else { return Vec::new() };
        let rest = server.partial.split_off(end + 1);
        let done = std::mem::replace(&mut server.partial, rest);
        server.keep(done.lines().map(clean).collect())
    }

    /// The unfinished last line, once the server stopped printing.
    pub fn flush(&mut self, id: &str) -> Vec<String> {
        let Some(server) = self.servers.get_mut(id).filter(|server| !server.partial.is_empty()) else {
            return Vec::new();
        };
        let line = clean(&std::mem::take(&mut server.partial));
        server.keep(vec![line])
    }

    /// Every server's kept lines, oldest first.
    pub fn kept(&self) -> Vec<(String, Vec<String>)> {
        self.servers
            .iter()
            .filter(|(_, server)| !server.lines.is_empty())
            .map(|(id, server)| (id.clone(), server.lines.iter().cloned().collect()))
            .collect()
    }

    pub fn forget(&mut self, id: &str) {
        self.servers.remove(id);
    }
}

/// Drops ANSI escape sequences and carriage returns, and cuts the line to `LINE_CHARS`.
fn clean(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\u{1b}' => {
                // CSI sequences end with a letter; other escapes are two characters long.
                if chars.next_if_eq(&'[').is_some() {
                    while chars.next().is_some_and(|c| !c.is_ascii_alphabetic()) {}
                } else {
                    chars.next();
                }
            }
            '\r' => {}
            c if c.is_control() && c != '\t' => {}
            c => out.push(c),
        }
    }
    out.chars().take(LINE_CHARS).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joins_split_lines_and_strips_colours() {
        let mut output = Output::default();
        assert!(output.push("a", "\u{1b}[32m[INFO] Don").is_empty());
        assert_eq!(output.push("a", "e (3.2s)!\u{1b}[0m\r\n> "), vec!["[INFO] Done (3.2s)!"]);
        assert_eq!(output.flush("a"), vec!["> "]);
        assert_eq!(output.kept(), vec![("a".to_owned(), vec!["[INFO] Done (3.2s)!".to_owned(), "> ".to_owned()])]);
    }
}
