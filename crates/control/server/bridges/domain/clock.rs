//! How long servers take to start, measured from the phases their agents report, so waiting players are told
//! what is left.

use std::collections::HashMap;
use std::sync::Mutex;

use crate::machines::domain::RunPhase;

/// A start that took longer is no guide for the next one.
const LONGEST_MS: i64 = 60 * 60_000;
const MINUTE: u32 = 60;
/// Agents before 0.1.0-rc.5 drop generic players while more than a minute is left. A start they can wait
/// out, two minutes, is therefore still sent to them as "about a minute".
const PATIENCE: u32 = 120;

#[derive(Clone, Copy)]
struct Began {
    phase: RunPhase,
    at: i64,
    /// Seen from its beginning, so its length may be kept.
    whole: bool,
}

/// Starts in flight, by server id; times are Unix milliseconds.
#[derive(Default)]
pub struct StartClock {
    running: Mutex<HashMap<String, Began>>,
}

impl StartClock {
    /// Follows a server into `phase`. Returns how many seconds its start took when this ends one. `whole` is
    /// false for a phase an agent repeats after it connected: it may have begun long before, and an agent that
    /// found the game's process running calls it online whether it is or not.
    pub fn observe(&self, server_id: &str, phase: RunPhase, now: i64, whole: bool) -> Option<u32> {
        let mut running = self.running.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        match phase {
            RunPhase::Installing | RunPhase::Starting => {
                if running.get(server_id).is_none_or(|began| began.phase != phase) {
                    running.insert(server_id.to_owned(), Began { phase, at: now, whole });
                }
                None
            }
            RunPhase::Online => {
                let began = running.remove(server_id)?;
                let took = now - began.at;
                let measured =
                    whole && began.whole && began.phase == RunPhase::Starting && (1..=LONGEST_MS).contains(&took);
                measured.then(|| seconds(took).max(1))
            }
            _ => {
                running.remove(server_id);
                None
            }
        }
    }

    /// Seconds since the start in flight began, and whether it is still installing.
    pub fn elapsed(&self, server_id: &str, now: i64) -> Option<(u32, bool)> {
        let running = self.running.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        running.get(server_id).map(|began| (seconds(now - began.at), began.phase == RunPhase::Installing))
    }
}

/// What a bridge is told about the time of a start.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StartTimes {
    pub elapsed: u32,
    /// 0 when unknown.
    pub expected: u32,
}

impl StartTimes {
    /// From milliseconds, as a wake that places the server measures itself.
    pub fn of_wake(elapsed_ms: i64, expected_ms: i64) -> Self {
        Self { elapsed: seconds(elapsed_ms), expected: seconds(expected_ms) }
    }

    /// Whole minutes left, for agents that know no seconds; 0 for a start of about a minute.
    pub fn minutes_left(self) -> u32 {
        let left = self.expected.saturating_sub(self.elapsed);
        if left > PATIENCE { left.div_ceil(MINUTE) } else { 0 }
    }
}

fn seconds(ms: i64) -> u32 {
    u32::try_from((ms + 500) / 1000).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_start_is_measured_from_starting_to_online() {
        let clock = StartClock::default();
        assert_eq!(clock.observe("a", RunPhase::Installing, 0, true), None);
        assert_eq!(clock.elapsed("a", 30_000), Some((30, true)));
        assert_eq!(clock.observe("a", RunPhase::Starting, 40_000, true), None);
        assert_eq!(clock.observe("a", RunPhase::Starting, 50_000, false), None, "the agent reconnected meanwhile");
        assert_eq!(clock.elapsed("a", 60_000), Some((20, false)));
        assert_eq!(clock.observe("a", RunPhase::Online, 130_000, true), Some(90));
        assert_eq!(clock.elapsed("a", 131_000), None);
    }

    #[test]
    fn starts_that_failed_or_were_seen_from_the_middle_are_not_kept() {
        let clock = StartClock::default();
        clock.observe("a", RunPhase::Starting, 0, true);
        clock.observe("a", RunPhase::Failed, 5_000, true);
        assert_eq!(clock.observe("a", RunPhase::Online, 9_000, true), None);
        clock.observe("a", RunPhase::Starting, 10_000, false);
        assert_eq!(clock.observe("a", RunPhase::Online, 20_000, true), None);
        clock.observe("a", RunPhase::Starting, 30_000, true);
        assert_eq!(clock.observe("a", RunPhase::Online, 40_000, false), None, "the agent restarted mid-start");
    }

    #[test]
    fn older_agents_get_minutes_only_for_a_start_nobody_waits_out() {
        assert_eq!(StartTimes { elapsed: 0, expected: 90 }.minutes_left(), 0);
        assert_eq!(StartTimes { elapsed: 30, expected: 290 }.minutes_left(), 5);
        assert_eq!(StartTimes { elapsed: 200, expected: 290 }.minutes_left(), 0);
    }
}
