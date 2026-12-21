//! Who gives up a place when a server of a library starts. Pure: the caller looks at the machines first and
//! carries the decision out after.

use std::collections::{HashMap, HashSet};

use super::{Holder, Reason, Refusal};

/// What a server of the library does with a place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Holding {
    /// Not running, so it holds none.
    Off,
    /// Waking, installing or starting.
    Busy,
    /// On its way down: its place is free once it is offline.
    Stopping,
    /// Online, with the players its agent counted lately; `None` when they are not known.
    Online(Option<u32>),
}

/// A server of the library as it is now.
#[derive(Clone, Debug)]
pub struct Member {
    pub id: String,
    pub name: String,
    /// What its container takes of the library's machine; 0 when it runs elsewhere.
    pub memory_mb: u32,
    pub holding: Holding,
    /// Whether whoever starts the other server may stop this one, and see its name.
    pub may_stop: bool,
    pub may_see: bool,
}

/// A member that holds a place.
pub type Occupant = Member;

/// What the library allows.
#[derive(Clone, Copy, Debug)]
pub struct Capacity {
    pub max_running: usize,
    /// Memory of the library's machine for its servers, and what the starting one takes; `None` when the
    /// library has no machine or the machine never reported its memory.
    pub memory: Option<(u32, u32)>,
}

impl Capacity {
    /// Whether the server may start beside `left`. Alone it always may: a server too large for the machine
    /// is refused by nobody today, and stopping others would not help it.
    fn takes(&self, left: &[&Occupant]) -> bool {
        left.is_empty() || (left.len() < self.max_running && self.fits_memory(left))
    }

    fn fits_memory(&self, left: &[&Occupant]) -> bool {
        let Some((room, needed)) = self.memory else { return true };
        let used = left.iter().fold(needed, |sum, member| sum.saturating_add(member.memory_mb));
        used <= room
    }
}

/// What a start in the library comes to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Decision {
    /// There is a free place.
    Admit,
    /// Start once these servers, by id, are offline.
    Swap(Vec<String>),
    Refuse(Refusal),
}

/// The members that hold a place when `server_id` asks for one. `starting` were admitted but may not have
/// been reported by their agent yet; `leaving` make room for one of those, which already counts for them.
pub fn occupied(
    members: &[Member],
    starting: &HashSet<String>,
    leaving: &HashMap<String, String>,
    server_id: &str,
) -> Vec<Occupant> {
    members
        .iter()
        .filter(|member| member.id != server_id && !leaving.contains_key(&member.id))
        .map(|member| match member.holding {
            Holding::Off if starting.contains(&member.id) => Occupant { holding: Holding::Busy, ..member.clone() },
            _ => member.clone(),
        })
        .filter(|member| member.holding != Holding::Off)
        .collect()
}

/// Decides about one start. Servers already stopping are waited for; beyond them the smallest set of idle
/// servers goes, the least memory first. When that is not enough, nothing is stopped.
pub fn decide(capacity: Capacity, occupants: &[Occupant]) -> Decision {
    let all: Vec<&Occupant> = occupants.iter().collect();
    if capacity.takes(&all) {
        return Decision::Admit;
    }
    let (stopping, up): (Vec<&Occupant>, Vec<&Occupant>) =
        all.into_iter().partition(|member| member.holding == Holding::Stopping);
    let swap =
        |gone: &[&Occupant]| Decision::Swap(stopping.iter().chain(gone).map(|member| member.id.clone()).collect());
    let without = |gone: &[&Occupant]| -> Vec<&Occupant> {
        up.iter().copied().filter(|member| gone.iter().all(|other| other.id != member.id)).collect()
    };
    if capacity.takes(&up) {
        return swap(&[]);
    }
    let mut idle: Vec<&Occupant> =
        up.iter().copied().filter(|member| member.holding == Holding::Online(Some(0))).collect();
    idle.sort_by(|a, b| a.memory_mb.cmp(&b.memory_mb).then_with(|| a.id.cmp(&b.id)));
    let stoppable: Vec<&Occupant> = idle.iter().copied().filter(|member| member.may_stop).collect();
    for size in 1..=stoppable.len() {
        if let Some(gone) = stoppable.windows(size).find(|gone| capacity.takes(&without(gone))) {
            return swap(gone);
        }
    }
    let left = without(&idle);
    let (reason, holders) = if capacity.takes(&left) {
        (Reason::Denied, idle.into_iter().filter(|member| !member.may_stop).collect())
    } else if left.len() < capacity.max_running {
        (Reason::Memory, left)
    } else {
        (Reason::Full, left)
    };
    Decision::Refuse(Refusal { reason, holders: holders.into_iter().map(Holder::of).collect() })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn member(id: &str, memory_mb: u32, holding: Holding) -> Member {
        Member { id: id.into(), name: id.into(), memory_mb, holding, may_stop: true, may_see: true }
    }

    fn slots(max_running: usize) -> Capacity {
        Capacity { max_running, memory: None }
    }

    fn swap(ids: &[&str]) -> Decision {
        Decision::Swap(ids.iter().map(|id| (*id).to_owned()).collect())
    }

    fn refused(decision: Decision) -> (Reason, Vec<String>) {
        let Decision::Refuse(refusal) = decision else { panic!("expected a refusal, got {decision:?}") };
        (refusal.reason, refusal.holders.into_iter().map(|holder| holder.id).collect())
    }

    #[test]
    fn a_full_library_swaps_the_smallest_idle_server_and_only_as_many_as_needed() {
        let up = [
            member("big", 4000, Holding::Online(Some(0))),
            member("small", 1000, Holding::Online(Some(0))),
            member("played", 500, Holding::Online(Some(3))),
        ];
        assert_eq!(decide(slots(4), &up), Decision::Admit);
        assert_eq!(decide(slots(3), &up), swap(&["small"]));
        assert_eq!(decide(slots(2), &up), swap(&["small", "big"]), "the limit was lowered while they ran");
    }

    #[test]
    fn players_unknown_counts_and_starting_servers_are_never_swapped_out() {
        for holding in [Holding::Online(Some(1)), Holding::Online(None), Holding::Busy] {
            let (reason, holders) = refused(decide(slots(1), &[member("a", 1, holding)]));
            assert_eq!((reason, holders), (Reason::Full, vec!["a".to_owned()]));
        }
        // One idle server is not enough: it keeps running and the one with players is named.
        let up = [member("idle", 1, Holding::Online(Some(0))), member("a", 1, Holding::Online(Some(2)))];
        assert_eq!(refused(decide(slots(1), &up)).1, ["a"]);
    }

    #[test]
    fn a_server_already_stopping_is_waited_for_before_another_one_goes() {
        let up = [member("idle", 1, Holding::Online(Some(0))), member("down", 1, Holding::Stopping)];
        assert_eq!(decide(slots(2), &up), swap(&["down"]));
        assert_eq!(decide(slots(1), &up), swap(&["down", "idle"]));
    }

    #[test]
    fn memory_of_the_machine_picks_one_large_server_over_two_small_ones() {
        let up = [
            member("one", 1000, Holding::Online(Some(0))),
            member("two", 1000, Holding::Online(Some(0))),
            member("three", 3000, Holding::Online(Some(0))),
        ];
        let need = |needed| Capacity { max_running: 9, memory: Some((6000, needed)) };
        assert_eq!(decide(need(1000), &up), Decision::Admit);
        assert_eq!(decide(need(2000), &up), swap(&["one"]));
        assert_eq!(decide(need(4000), &up), swap(&["three"]));
        let played = [member("played", 3000, Holding::Online(Some(1)))];
        assert_eq!(refused(decide(need(4000), &played)).0, Reason::Memory);
        assert_eq!(decide(need(9000), &[]), Decision::Admit, "alone, it starts as without a library");
    }

    #[test]
    fn an_idle_server_the_caller_has_no_power_over_stays_and_is_named() {
        let up = [Member { may_stop: false, ..member("a", 1, Holding::Online(Some(0))) }];
        assert_eq!(refused(decide(slots(1), &up)), (Reason::Denied, vec!["a".to_owned()]));
    }

    #[test]
    fn a_swap_in_flight_counts_once() {
        let members = [member("old", 1, Holding::Stopping), member("new", 1, Holding::Off)];
        let starting = HashSet::from(["new".to_owned()]);
        let leaving = HashMap::from([("old".to_owned(), "new".to_owned())]);
        let holding: Vec<_> =
            occupied(&members, &starting, &leaving, "third").into_iter().map(|m| (m.id, m.holding)).collect();
        assert_eq!(holding, [("new".to_owned(), Holding::Busy)]);
    }
}
