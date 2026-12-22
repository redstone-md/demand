//! Who goes to sleep when a server starts on a machine. Pure: the caller looks at the machines first and
//! carries the decision out after.

use super::{Holder, Reason, Refusal};

/// What a server does with the memory and the place it needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Holding {
    /// Not running, so it holds none.
    Off,
    /// Waking, installing or starting.
    Busy,
    /// On its way down: what it holds is free once it is offline.
    Stopping,
    /// Online, with the players its agent counted lately; `None` when they are not known.
    Online(Option<u32>),
}

/// A server on the machine a start goes to, or under the same limit as the starting one.
#[derive(Clone, Debug)]
pub struct Member {
    pub id: String,
    pub name: String,
    /// What its container takes of that machine; 0 when it runs elsewhere.
    pub memory_mb: u32,
    /// Under the same limit as the server that starts.
    pub limited: bool,
    pub holding: Holding,
    /// Whether whoever starts the other server may stop this one, and see its name.
    pub may_stop: bool,
    pub may_see: bool,
}

/// What there is for the server that starts and those running beside it.
#[derive(Clone, Copy, Debug)]
pub struct Capacity {
    /// How many servers of its limit run at a time; `None` without a limit.
    pub max_running: Option<usize>,
    /// Memory of the machine for its servers, and what the starting one takes; `None` when no machine is
    /// known yet or it never reported its memory.
    pub memory: Option<(u32, u32)>,
}

impl Capacity {
    fn takes(&self, left: &[&Member]) -> bool {
        self.has_place(left) && self.has_memory(left)
    }

    fn has_place(&self, left: &[&Member]) -> bool {
        self.max_running.is_none_or(|max| left.iter().filter(|member| member.limited).count() < max)
    }

    /// A server alone on its machine always starts: stopping others would not help one that is too large.
    fn has_memory(&self, left: &[&Member]) -> bool {
        let Some((room, needed)) = self.memory else { return true };
        let used = left.iter().fold(0u32, |sum, member| sum.saturating_add(member.memory_mb));
        used == 0 || used.saturating_add(needed) <= room
    }
}

/// What a start comes to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Decision {
    /// There is room.
    Admit,
    /// Start once these servers, by id, are offline.
    Swap(Vec<String>),
    Refuse(Refusal),
}

/// Decides about one start beside `running`. Servers already stopping are waited for; beyond them the smallest
/// set of empty servers goes, the least memory first. When that is not enough, nothing is stopped.
pub fn decide(capacity: Capacity, running: &[Member]) -> Decision {
    let all: Vec<&Member> = running.iter().collect();
    if capacity.takes(&all) {
        return Decision::Admit;
    }
    let (stopping, up): (Vec<&Member>, Vec<&Member>) =
        all.into_iter().partition(|member| member.holding == Holding::Stopping);
    let swap = |gone: &[&Member]| Decision::Swap(stopping.iter().chain(gone).map(|member| member.id.clone()).collect());
    if capacity.takes(&up) {
        return swap(&[]);
    }
    let empty: Vec<&Member> = up.iter().copied().filter(|member| member.holding == Holding::Online(Some(0))).collect();
    let stoppable: Vec<&Member> = empty.iter().copied().filter(|member| member.may_stop).collect();
    if let Some(gone) = fewest(&stoppable, |gone| capacity.takes(&without(&up, gone))) {
        return swap(&gone);
    }
    let left = without(&up, &empty);
    let (reason, holders): (_, Vec<&Member>) = if capacity.takes(&left) {
        (Reason::Denied, empty.into_iter().filter(|member| !member.may_stop).collect())
    } else if capacity.has_place(&left) {
        (Reason::Memory, left.into_iter().filter(|member| member.memory_mb > 0).collect())
    } else {
        (Reason::Full, left.into_iter().filter(|member| member.limited).collect())
    };
    Decision::Refuse(Refusal { reason, holders: holders.into_iter().map(Holder::of).collect() })
}

fn without<'a>(members: &[&'a Member], gone: &[&Member]) -> Vec<&'a Member> {
    members.iter().copied().filter(|member| gone.iter().all(|other| other.id != member.id)).collect()
}

/// The fewest of `idle` that are `enough`, the least memory first. Stopping a server frees a place, memory or
/// both, so taking the largest of those under the limit and the largest of the others always finds the smallest
/// number; neighbours by memory keep what is stopped close to what is needed.
fn fewest<'a>(idle: &[&'a Member], enough: impl Fn(&[&Member]) -> bool) -> Option<Vec<&'a Member>> {
    let weight = |gone: &[&Member]| gone.iter().map(|member| u64::from(member.memory_mb)).sum::<u64>();
    let mut idle = idle.to_vec();
    idle.sort_by(|a, b| a.memory_mb.cmp(&b.memory_mb).then_with(|| a.id.cmp(&b.id)));
    let (limited, others): (Vec<&Member>, Vec<&Member>) = idle.iter().copied().partition(|member| member.limited);
    (1..=idle.len()).find_map(|size| {
        let mut best: Option<Vec<&Member>> = None;
        for places in size.saturating_sub(others.len())..=size.min(limited.len()) {
            for some in runs(&limited, places) {
                for more in runs(&others, size - places) {
                    let gone = [some, more].concat();
                    if enough(&gone) && best.as_ref().is_none_or(|best| weight(&gone) < weight(best)) {
                        best = Some(gone);
                    }
                }
            }
        }
        best
    })
}

/// Every run of `length` neighbours; one empty run for 0.
fn runs<T>(items: &[T], length: usize) -> impl Iterator<Item = &[T]> {
    (0..=items.len().saturating_sub(length)).map(move |from| &items[from..from + length]).take(match length {
        0 => 1,
        _ => usize::MAX,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const EMPTY: Holding = Holding::Online(Some(0));

    fn member(id: &str, memory_mb: u32, holding: Holding) -> Member {
        Member { id: id.into(), name: id.into(), memory_mb, limited: false, holding, may_stop: true, may_see: true }
    }

    fn limited(id: &str, memory_mb: u32, holding: Holding) -> Member {
        Member { limited: true, ..member(id, memory_mb, holding) }
    }

    fn places(max_running: usize) -> Capacity {
        Capacity { max_running: Some(max_running), memory: None }
    }

    fn memory(room: u32, needed: u32) -> Capacity {
        Capacity { max_running: None, memory: Some((room, needed)) }
    }

    fn swap(ids: &[&str]) -> Decision {
        Decision::Swap(ids.iter().map(|id| (*id).to_owned()).collect())
    }

    fn refused(decision: Decision) -> (Reason, Vec<String>) {
        let Decision::Refuse(refusal) = decision else { panic!("expected a refusal, got {decision:?}") };
        (refusal.reason, refusal.holders.into_iter().map(|holder| holder.id).collect())
    }

    #[test]
    fn a_full_limit_swaps_the_smallest_empty_server_and_only_as_many_as_needed() {
        let up = [
            limited("big", 4000, EMPTY),
            limited("small", 1000, EMPTY),
            limited("played", 500, Holding::Online(Some(3))),
            member("outside", 1, EMPTY),
        ];
        assert_eq!(decide(places(4), &up), Decision::Admit);
        assert_eq!(decide(places(3), &up), swap(&["small"]));
        assert_eq!(decide(places(2), &up), swap(&["small", "big"]), "the limit was lowered while they ran");
    }

    #[test]
    fn players_unknown_counts_and_starting_servers_are_never_swapped_out() {
        for holding in [Holding::Online(Some(1)), Holding::Online(None), Holding::Busy] {
            let (reason, holders) = refused(decide(places(1), &[limited("a", 1, holding)]));
            assert_eq!((reason, holders), (Reason::Full, vec!["a".to_owned()]));
            let (reason, holders) = refused(decide(memory(6000, 4000), &[member("a", 3000, holding)]));
            assert_eq!((reason, holders), (Reason::Memory, vec!["a".to_owned()]));
        }
        // One empty server is not enough: it keeps running and the one with players is named.
        let up = [limited("empty", 1, EMPTY), limited("a", 1, Holding::Online(Some(2)))];
        assert_eq!(refused(decide(places(1), &up)).1, ["a"]);
    }

    #[test]
    fn a_server_already_stopping_is_waited_for_before_another_one_goes() {
        let up = [limited("empty", 1, EMPTY), limited("down", 1, Holding::Stopping)];
        assert_eq!(decide(places(2), &up), swap(&["down"]));
        assert_eq!(decide(places(1), &up), swap(&["down", "empty"]));
    }

    #[test]
    fn memory_of_the_machine_picks_one_large_server_over_two_small_ones() {
        let up = [member("one", 1000, EMPTY), member("two", 1000, EMPTY), member("three", 3000, EMPTY)];
        assert_eq!(decide(memory(6000, 1000), &up), Decision::Admit);
        assert_eq!(decide(memory(6000, 2000), &up), swap(&["one"]));
        assert_eq!(decide(memory(6000, 4000), &up), swap(&["three"]));
        assert_eq!(decide(memory(6000, 9000), &[]), Decision::Admit, "alone, it always starts");
        let elsewhere = [limited("elsewhere", 0, Holding::Online(Some(1)))];
        assert_eq!(decide(memory(6000, 9000), &elsewhere), Decision::Admit, "alone on its machine");
    }

    #[test]
    fn a_limit_and_the_memory_are_met_by_the_fewest_servers_together() {
        let both = Capacity { max_running: Some(2), memory: Some((6000, 3000)) };
        let up = [
            limited("elsewhere", 0, EMPTY),
            limited("here", 2000, EMPTY),
            member("other", 2000, EMPTY),
            member("large", 2500, Holding::Online(Some(4))),
        ];
        // `here` frees a place, `elsewhere` would too but no memory; one of the machine's servers has to go as well.
        assert_eq!(decide(both, &up[1..]), swap(&["here", "other"]));
        assert_eq!(decide(both, &up[..3]), swap(&["here"]));
    }

    #[test]
    fn an_empty_server_the_caller_has_no_power_over_stays_and_is_named() {
        let up = [Member { may_stop: false, ..member("a", 3000, EMPTY) }];
        assert_eq!(refused(decide(memory(6000, 4000), &up)), (Reason::Denied, vec!["a".to_owned()]));
        let other = [up[0].clone(), member("b", 3500, EMPTY)];
        assert_eq!(decide(memory(7000, 4000), &other), swap(&["b"]), "one they may stop goes instead");
    }
}
