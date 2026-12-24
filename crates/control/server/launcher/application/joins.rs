//! Joins a game announced and its server has yet to ask about.

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

/// A server asks within a second or two.
const TTL: Duration = Duration::from_secs(30);

/// Kept in memory: an entry is worth nothing after half a minute.
#[derive(Default)]
pub struct Joins(Mutex<HashMap<String, (String, Instant)>>);

impl Joins {
    /// `secret` is what the game and the server agreed on for this join.
    pub fn announce(&self, secret: &str, player_id: &str) {
        let mut joins = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        joins.retain(|_, (_, at)| at.elapsed() < TTL);
        joins.insert(secret.to_owned(), (player_id.to_owned(), Instant::now()));
    }

    /// Who announced `secret`.
    pub fn confirm(&self, secret: &str) -> Option<String> {
        let joins = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        joins.get(secret).filter(|(_, at)| at.elapsed() < TTL).map(|(player, _)| player.clone())
    }
}
