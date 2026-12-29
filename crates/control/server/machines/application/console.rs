//! The recent console of each server on a connected machine, numbered so a browser can ask for what it
//! has not seen yet.

use std::collections::VecDeque;

use crate::machines::domain::ConsoleLine;

/// Lines kept per server; the agent keeps as many and sends them again on reconnect.
const KEPT: usize = 500;
/// Lines taken from one agent message, the newest.
const MAX_BATCH: usize = 500;
/// Characters kept of one line, as many as the agent sends.
pub const LINE_CHARS: usize = 16_000;
/// Bytes kept per server.
const KEPT_BYTES: usize = 1 << 20;

#[derive(Default)]
pub struct ConsoleLog {
    lines: VecDeque<ConsoleLine>,
    /// The size of their texts.
    bytes: usize,
    /// The number of the line after the last one.
    next: u64,
}

/// Lines a browser has not seen, and where to continue.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ConsoleSlice {
    /// The connection the lines came from: a new one starts the numbering again.
    pub session: u64,
    /// Pass back to get the lines after these.
    pub next: u64,
    pub lines: Vec<ConsoleLine>,
    /// The lines replace what the browser shows: it asked from another session, or lines it missed are gone.
    pub reset: bool,
    /// Unix milliseconds since the server has been online, as this connection saw it.
    pub online_since: Option<i64>,
    /// Unix milliseconds of the last message from the machine's agent.
    pub contact_at: Option<i64>,
}

impl ConsoleLog {
    /// Adds lines the game printed, received at `at`.
    pub fn append(&mut self, lines: Vec<String>, at: i64) {
        let skip = lines.len().saturating_sub(MAX_BATCH);
        for text in lines.into_iter().skip(skip) {
            self.push(ConsoleLine::output(at, text));
        }
    }

    /// Adds one line, dropping the oldest when the log is full.
    pub fn push(&mut self, mut line: ConsoleLine) {
        if line.text.chars().nth(LINE_CHARS).is_some() {
            line.text = line.text.chars().take(LINE_CHARS).collect();
        }
        self.bytes += line.text.len();
        self.lines.push_back(line);
        while self.lines.len() > KEPT || self.bytes > KEPT_BYTES {
            self.bytes -= self.lines.pop_front().map_or(0, |old| old.text.len());
        }
        self.next += 1;
    }

    /// The lines after `after` of session `session`; every kept line when the browser has none of them.
    pub fn since(&self, session: u64, after: Option<(u64, u64)>) -> ConsoleSlice {
        let first = self.next - self.lines.len() as u64;
        let from = match after {
            Some((seen, next)) if seen == session && (first..=self.next).contains(&next) => Some(next),
            _ => None,
        };
        let skip = from.map_or(0, |next| (next - first) as usize);
        ConsoleSlice {
            session,
            next: self.next,
            lines: self.lines.iter().skip(skip).cloned().collect(),
            reset: from.is_none(),
            ..ConsoleSlice::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sends_only_new_lines_and_resets_when_lines_were_dropped() {
        let mut log = ConsoleLog::default();
        log.append((0..KEPT).map(|n| n.to_string()).collect(), 1);
        let all = log.since(7, None);
        assert!(all.reset && all.lines.len() == KEPT);
        log.push(ConsoleLine::command(2, "list".to_owned(), "andy"));
        let next = log.since(7, Some((7, all.next)));
        assert_eq!((next.reset, next.lines), (false, vec![ConsoleLine::command(2, "list".to_owned(), "andy")]));
        // Line 0 was dropped to make room, so a browser that stopped before it starts over.
        assert!(log.since(7, Some((7, 0))).reset);
        assert!(log.since(8, Some((7, next.next))).reset);
    }
}
