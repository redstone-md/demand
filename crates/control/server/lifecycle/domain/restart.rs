//! When a crashed server is started again: a few times in a short while, then it stays failed, since a server
//! that keeps crashing needs its owner.

/// Automatic restarts within [`WINDOW_MS`]; one more crash leaves the server failed.
pub const MAX_RESTARTS: usize = 3;
pub const WINDOW_MS: i64 = 10 * 60_000;

/// Which attempt a crash at `now` leads to, counting from 1, given when earlier restarts happened; `None` when
/// the server used them up. Times are Unix milliseconds.
pub fn next_restart(earlier: &[i64], now: i64) -> Option<usize> {
    let recent = earlier.iter().filter(|at| now - **at < WINDOW_MS).count();
    (recent < MAX_RESTARTS).then_some(recent + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_restarts_in_ten_minutes_then_none_until_one_is_old() {
        let minute = 60_000;
        assert_eq!(next_restart(&[], 0), Some(1));
        assert_eq!(next_restart(&[0, minute], 2 * minute), Some(3));
        assert_eq!(next_restart(&[0, minute, 2 * minute], 3 * minute), None);
        assert_eq!(next_restart(&[0, minute, 2 * minute], WINDOW_MS), Some(3));
    }
}
