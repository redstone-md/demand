//! What each server printed lately, kept so a new gateway session can send it again.

use std::collections::{HashMap, VecDeque};

use demand_protocol::v1::ConsoleOutput;

use super::players::Question;
use super::{Supervisor, lock};

/// Lines kept per server.
const KEPT: usize = 500;
/// Longer lines are cut, so one runaway line cannot fill a message. A Rust server prints every permission of a group
/// in one line.
const LINE_CHARS: usize = 16_000;
/// Bytes kept per server: a new session gets them in one message.
const KEPT_BYTES: usize = 1 << 20;

#[derive(Default)]
pub struct Output {
    servers: HashMap<String, Server>,
}

#[derive(Default)]
struct Server {
    lines: VecDeque<String>,
    /// The size of `lines`.
    bytes: usize,
    /// The end of the last chunk when it did not end a line.
    partial: String,
    /// Lines printed since the agent runs; kept ones are the last of them.
    printed: u64,
    /// A question the agent typed into the console and waits on.
    question: Option<Question>,
}

impl Server {
    fn keep(&mut self, mut lines: Vec<String>) -> Vec<String> {
        if let Some(question) = &mut self.question {
            lines.retain(|line| !question.hear(line));
        }
        self.printed += lines.len() as u64;
        for line in &lines {
            self.lines.push_back(shown(line));
            self.bytes += self.lines.back().map_or(0, String::len);
            while self.lines.len() > KEPT || self.bytes > KEPT_BYTES {
                self.bytes -= self.lines.pop_front().map_or(0, |old| old.len());
            }
        }
        lines
    }
}

impl Output {
    /// Adds a chunk of console output and returns the lines it completed, without terminal colours and
    /// uncut, so a readiness marker late in a long line still matches; what is kept is cut.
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
        // Cut off, a number could read as a smaller one.
        server.question = None;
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

    /// The last `count` lines of one server, oldest first.
    pub fn last(&self, id: &str, count: usize) -> Vec<String> {
        let Some(server) = self.servers.get(id) else { return Vec::new() };
        server.lines.iter().skip(server.lines.len().saturating_sub(count)).cloned().collect()
    }

    /// How many lines the server printed so far, a mark for `said_since`.
    pub fn mark(&self, id: &str) -> u64 {
        self.servers.get(id).map_or(0, |server| server.printed)
    }

    /// The kept lines printed after `mark`, oldest first.
    pub fn since(&self, id: &str, mark: u64) -> Vec<String> {
        self.last(id, usize::try_from(self.mark(id).saturating_sub(mark)).unwrap_or(KEPT))
    }

    /// Whether a line after `mark` has one of `texts` in it.
    pub fn said_since(&self, id: &str, mark: u64, texts: &[&str]) -> bool {
        self.since(id, mark).iter().any(|line| texts.iter().any(|text| line.contains(text)))
    }

    /// Reads the answer to `question` from the lines that follow, and keeps them off the console.
    pub fn ask(&mut self, id: &str, question: Question) {
        self.servers.entry(id.to_owned()).or_default().question = Some(question);
    }

    /// Takes the question back with what it heard.
    pub fn asked(&mut self, id: &str) -> Option<Question> {
        self.servers.get_mut(id)?.question.take()
    }

    pub fn forget(&mut self, id: &str) {
        self.servers.remove(id);
    }
}

impl Supervisor {
    /// Records console output and sends the lines it completed to the gateway session, under the output
    /// lock so a new session's snapshot and the queue never overlap. Returns the lines uncut.
    pub(super) fn print(&self, id: &str, record: impl FnOnce(&mut Output) -> Vec<String>) -> Vec<String> {
        let mut output = lock(&self.inner.output);
        let lines = record(&mut output);
        if !lines.is_empty() {
            let shown = lines.iter().map(|line| shown(line)).collect();
            let _ = self.inner.console.try_send(ConsoleOutput { id: id.to_owned(), lines: shown });
        }
        lines
    }
}

/// A line as the console shows it: cut to `LINE_CHARS`.
pub fn shown(line: &str) -> String {
    line.chars().take(LINE_CHARS).collect()
}

/// Drops ANSI escape sequences, carriage returns and other control characters.
pub fn clean(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\u{1b}' => match chars.next() {
                // CSI: parameter and intermediate bytes, then one final byte from @ to ~.
                Some('[') => while chars.next().is_some_and(|c| !('@'..='~').contains(&c)) {},
                // OSC, such as a window title: ends with BEL or ESC \.
                Some(']') => {
                    while let Some(c) = chars.next() {
                        if c == '\u{7}' || (c == '\u{1b}' && chars.next_if_eq(&'\\').is_some()) {
                            break;
                        }
                    }
                }
                _ => {}
            },
            '\r' => {}
            c if c.is_control() && c != '\t' => {}
            c => out.push(c),
        }
    }
    out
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
        assert_eq!(clean("\u{1b}]0;title\u{7}x\u{1b}[200~y"), "xy");
        assert_eq!(output.last("a", 1), vec!["> "]);
        assert_eq!(output.kept(), vec![("a".to_owned(), vec!["[INFO] Done (3.2s)!".to_owned(), "> ".to_owned()])]);
    }
}
