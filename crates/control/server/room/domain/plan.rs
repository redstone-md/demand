//! Where a server starts and what has to stop for it: every place it could go to is weighed by the same rules,
//! and the one that disturbs the fewest servers wins.

use std::collections::{HashMap, HashSet};

use super::{Capacity, Decision, Holding, Member, decide};

/// Where a start may go.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    /// The machine the server is on, as it is.
    Current,
    /// Another of the owner's machines, with room for it now; automatic placement picks it.
    Placed,
    /// This own machine, once servers there made room.
    Own(String),
    /// A cloud machine still to be created, which costs money: only when nothing else will do.
    Cloud,
}

/// A place the server could start at, with the servers there and those of its limit.
#[derive(Clone, Debug)]
pub struct Site {
    pub target: Target,
    pub members: Vec<Member>,
    /// Memory of the machine for its servers, and what the starting one takes.
    pub memory: Option<(u32, u32)>,
}

/// Everything a decision about one start looks at.
#[derive(Clone, Debug)]
pub struct Grounds {
    pub server_id: String,
    pub holding: Holding,
    /// How many servers of its limit run at a time.
    pub max_running: Option<usize>,
    /// In the order they are preferred; never empty.
    pub sites: Vec<Site>,
}

#[derive(Clone, Debug)]
pub struct Plan {
    pub target: Target,
    pub decision: Decision,
    /// The servers running at that place or under the limit.
    pub running: Vec<Member>,
}

/// The members that hold room when `server_id` asks for some. `starting` were admitted but may not have been
/// reported by their agent yet; `leaving` were told to stop for another server, whatever the agent still says.
pub fn occupied(
    members: &[Member],
    starting: &HashSet<String>,
    leaving: &HashMap<String, String>,
    server_id: &str,
) -> Vec<Member> {
    let holding = |member: &Member| match member.holding {
        Holding::Off if starting.contains(&member.id) => Holding::Busy,
        Holding::Online(_) if leaving.contains_key(&member.id) => Holding::Stopping,
        holding => holding,
    };
    members
        .iter()
        .filter(|member| member.id != server_id)
        .map(|member| Member { holding: holding(member), ..member.clone() })
        .filter(|member| member.holding != Holding::Off)
        .collect()
}

/// The place where the fewest servers have to stop; the first of equals, and a new cloud machine only when every
/// other place refuses. When all refuse, the first one says why.
pub fn plan(grounds: Grounds, starting: &HashSet<String>, leaving: &HashMap<String, String>) -> Option<Plan> {
    let Grounds { server_id, max_running, sites, .. } = grounds;
    let plans = sites.into_iter().map(|Site { target, members, memory }| {
        let running = occupied(&members, starting, leaving, &server_id);
        Plan { target, decision: decide(Capacity { max_running, memory }, &running), running }
    });
    plans.min_by_key(|plan| {
        let stops = match &plan.decision {
            Decision::Admit => 0,
            // One that stops anyway only takes a moment.
            Decision::Swap(ids) => {
                let up = |member: &&Member| member.holding != Holding::Stopping && ids.contains(&member.id);
                plan.running.iter().filter(up).count()
            }
            Decision::Refuse(_) => return (true, false, 0),
        };
        (false, plan.target == Target::Cloud, stops)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn member(id: &str, memory_mb: u32, holding: Holding) -> Member {
        Member { id: id.into(), name: id.into(), memory_mb, limited: false, holding, may_stop: true, may_see: true }
    }

    /// The target of a 3000 MiB server and the servers that stop for it; `None` when it is refused.
    fn planned(sites: Vec<(Target, Option<Vec<Member>>)>) -> Option<(Target, Vec<String>)> {
        let site = |(target, members): (Target, Option<Vec<Member>>)| Site {
            target,
            memory: members.is_some().then_some((5000, 3000)),
            members: members.unwrap_or_default(),
        };
        let sites = sites.into_iter().map(site).collect();
        let grounds = Grounds { server_id: "new".into(), holding: Holding::Off, max_running: None, sites };
        let plan = plan(grounds, &HashSet::new(), &HashMap::new()).unwrap();
        match plan.decision {
            Decision::Admit => Some((plan.target, Vec::new())),
            Decision::Swap(ids) => Some((plan.target, ids)),
            Decision::Refuse(_) => None,
        }
    }

    #[test]
    fn room_elsewhere_comes_before_a_swap_and_a_swap_before_a_new_cloud_machine() {
        let (empty, played) = (Holding::Online(Some(0)), Holding::Online(Some(2)));
        let home = |holding| (Target::Current, Some(vec![member("a", 3000, holding)]));
        let (placed, cloud) = ((Target::Placed, None), (Target::Cloud, None));
        assert_eq!(planned(vec![(Target::Current, Some(vec![])), placed.clone()]), Some((Target::Current, vec![])));
        assert_eq!(planned(vec![home(empty), placed.clone()]), Some((Target::Placed, vec![])));
        let stopping = home(Holding::Stopping);
        assert_eq!(planned(vec![stopping, placed]), Some((Target::Current, vec!["a".into()])), "no needless move");
        assert_eq!(planned(vec![home(empty), cloud.clone()]), Some((Target::Current, vec!["a".into()])));
        assert_eq!(planned(vec![home(played), cloud]), Some((Target::Cloud, vec![])));
        assert_eq!(planned(vec![home(played)]), None);
    }

    #[test]
    fn a_server_without_a_machine_goes_where_the_fewest_stop() {
        let empty = Holding::Online(Some(0));
        let two = (Target::Own("m1".into()), Some(vec![member("a", 2200, empty), member("b", 2400, empty)]));
        let one = (Target::Own("m2".into()), Some(vec![member("c", 3000, empty)]));
        assert_eq!(planned(vec![two, one]), Some((Target::Own("m2".into()), vec!["c".into()])));
    }

    #[test]
    fn a_server_told_to_stop_is_waited_for_and_the_one_it_makes_room_for_already_counts() {
        let members = [member("old", 1, Holding::Online(Some(0))), member("new", 1, Holding::Off)];
        let starting = HashSet::from(["new".to_owned()]);
        let leaving = HashMap::from([("old".to_owned(), "new".to_owned())]);
        let holding: Vec<_> =
            occupied(&members, &starting, &leaving, "third").into_iter().map(|m| (m.id, m.holding)).collect();
        assert_eq!(holding, [("old".to_owned(), Holding::Stopping), ("new".to_owned(), Holding::Busy)]);
    }
}
