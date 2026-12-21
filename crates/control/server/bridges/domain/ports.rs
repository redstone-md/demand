//! Which port a bridge on the game's own machine takes, and where a new game goes behind one.

use std::collections::HashSet;

/// Minecraft's own port, which players need not type.
pub const PLAYERS_FROM: u16 = 25565;
/// Games behind a bridge listen here, away from the ports owners type for their servers.
pub const GAMES_FROM: u16 = 35565;
const TRIES: u16 = 1000;

/// The first port at or after `from` that is not `taken`.
pub fn first_free(from: u16, taken: &HashSet<u16>) -> Option<u16> {
    (from..=from.saturating_add(TRIES)).find(|port| !taken.contains(port))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_port_no_game_bridge_or_link_uses_is_picked() {
        assert_eq!(first_free(PLAYERS_FROM, &HashSet::new()), Some(25565));
        // The game's own port, another bridge's and the link port are all in the set.
        assert_eq!(first_free(PLAYERS_FROM, &HashSet::from([25565, 25566, 25568])), Some(25567));
        assert_eq!(first_free(PLAYERS_FROM, &(25565..=26565).collect()), None);
    }
}
