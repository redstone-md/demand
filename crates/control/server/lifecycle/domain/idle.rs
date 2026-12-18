//! Sleep on idle: a server online with nobody playing for `idle_after` minutes stops, and its machine
//! sleeps with it.

use crate::machines::domain::{Players, RunPhase};

/// Agents count every 30 seconds; a count older than three rounds says nothing about now.
const STALE_MS: i64 = 90_000;
const MINUTE_MS: i64 = 60_000;

/// What to do with a server after looking at it once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdleVerdict {
    /// Leave it running; `empty_since` is when it was last seen becoming empty, `None` while the clock
    /// does not run.
    Keep {
        empty_since: Option<i64>,
    },
    Stop,
}

/// The number of players a count says is online now; `None` when there is no count or it is stale.
pub fn current_count(players: Option<&Players>, now: i64) -> Option<u32> {
    players.filter(|players| now - players.at <= STALE_MS).map(|players| players.online)
}

/// Decides about one server. Times are Unix milliseconds, `idle_after` minutes (0 never stops). The clock
/// runs only while the server is online with a known count of zero, so install and start time, a lost
/// count and a control plane restart all restart it rather than stop a server early.
pub fn judge(
    phase: RunPhase,
    players: Option<u32>,
    empty_since: Option<i64>,
    now: i64,
    idle_after: u32,
) -> IdleVerdict {
    if phase != RunPhase::Online || idle_after == 0 || players != Some(0) {
        return IdleVerdict::Keep { empty_since: None };
    }
    let since = empty_since.unwrap_or(now);
    if now - since >= i64::from(idle_after) * MINUTE_MS {
        IdleVerdict::Stop
    } else {
        IdleVerdict::Keep { empty_since: Some(since) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const START: i64 = 1_000_000;

    #[test]
    fn an_empty_online_server_stops_once_idle_after_has_passed() {
        let first = judge(RunPhase::Online, Some(0), None, START, 10);
        assert_eq!(first, IdleVerdict::Keep { empty_since: Some(START) });
        let early = judge(RunPhase::Online, Some(0), Some(START), START + 10 * MINUTE_MS - 1, 10);
        assert_eq!(early, IdleVerdict::Keep { empty_since: Some(START) });
        assert_eq!(judge(RunPhase::Online, Some(0), Some(START), START + 10 * MINUTE_MS, 10), IdleVerdict::Stop);
    }

    #[test]
    fn players_unknown_counts_starting_phases_and_never_reset_the_clock() {
        let late = START + 60 * MINUTE_MS;
        let reset = IdleVerdict::Keep { empty_since: None };
        assert_eq!(judge(RunPhase::Online, Some(1), Some(START), late, 10), reset);
        assert_eq!(judge(RunPhase::Online, None, Some(START), late, 10), reset);
        assert_eq!(judge(RunPhase::Starting, Some(0), Some(START), late, 10), reset);
        assert_eq!(judge(RunPhase::Online, Some(0), Some(START), late, 0), reset);
    }

    #[test]
    fn a_stale_count_is_unknown() {
        let players = Players { online: 0, max: Some(20), names: Vec::new(), at: START };
        assert_eq!(current_count(Some(&players), START + STALE_MS), Some(0));
        assert_eq!(current_count(Some(&players), START + STALE_MS + 1), None);
    }
}
