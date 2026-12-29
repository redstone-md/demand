//! Where a server could start: the machine it is on, another one with room, one where empty servers could make
//! room, or a new cloud machine, with what runs at each.

use demand_protocol::container_memory_mb;
use voltrs::Result;

use super::live::LiveFleet;
use crate::access::domain::Capability;
use crate::lifecycle::Lifecycle;
use crate::machines::domain::{OwnMachine, best, usable_mb};
use crate::moves::Moves;
use crate::room::domain::{Limit, Member, Site, Target};
use crate::servers::application::Home;
use crate::servers::domain::Server;

/// The server that starts and the limit it is under, with the ids of that limit's servers.
pub(super) struct Look<'a> {
    pub server: &'a Server,
    pub limit: Option<&'a Limit>,
    pub under_limit: &'a [String],
}

impl LiveFleet {
    /// The places `look.server` may go to, the preferred first.
    pub(super) async fn sites(&self, look: &Look<'_>) -> Result<Vec<Site>> {
        let server = look.server;
        // A wake cut short, or a released server moved to a chosen machine, goes on where it was.
        // The wake also takes it back where its data is should that machine be gone.
        let pending = server.restore_pending && server.machine_id.is_some();
        let bound = !server.auto_placed
            || (pending && (!server.auto_cloud || self.servers().bound(server, self.machines()).await?.is_some()));
        let home = if bound { Home::Stays } else { self.servers().home(server, self.machines()).await? };
        match home {
            Home::Stays => Ok(vec![self.current(look).await?]),
            // Its files are on a machine that says nothing; the wake knows whether a backup may replace them.
            Home::Offline { .. } => Ok(vec![self.elsewhere(look, Target::Placed).await?]),
            Home::Full { machine_id, .. } => {
                // One that runs only in the cloud leaves even with room to spare.
                let mut sites = if server.auto_cloud { Vec::new() } else { vec![self.current(look).await?] };
                // A server takes its files along: straight to a machine that can receive them, or in a backup.
                let moves = &self.app.state::<Moves>().service;
                let backed_up = self.app.state::<Lifecycle>().ondemand.backup_outlives(server).await?;
                let movable = backed_up || moves.can_carry(&machine_id, None);
                if !movable && server.auto_cloud {
                    // The wake refuses it and says why, so no other server is stopped for it.
                    return Ok(vec![Site { target: Target::Placed, members: Vec::new(), memory: None }]);
                }
                if movable {
                    let mut own = self.candidates(server, Some(&machine_id)).await?;
                    own.retain(|own| backed_up || moves.can_carry(&machine_id, Some(&own.machine_id)));
                    if best(&own, server.memory_mb).is_some() {
                        sites.push(self.elsewhere(look, Target::Placed).await?);
                    } else if self.may_buy(server).await? {
                        sites.push(self.elsewhere(look, Target::Cloud).await?);
                    }
                }
                if sites.is_empty() {
                    // The wake says what is missing.
                    sites.push(self.elsewhere(look, Target::Placed).await?);
                }
                Ok(sites)
            }
            Home::None => self.first(look).await,
        }
    }

    /// Where an automatic server without a machine may go: an own machine with room, else the ones where others
    /// may sleep for it, else a cloud.
    async fn first(&self, look: &Look<'_>) -> Result<Vec<Site>> {
        let own = self.candidates(look.server, None).await?;
        if best(&own, look.server.memory_mb).is_some() {
            return Ok(vec![self.elsewhere(look, Target::Placed).await?]);
        }
        let needed = container_memory_mb(look.server.memory_mb);
        let mut sites = Vec::new();
        for machine in own {
            let room = machine.total_mb.saturating_sub(machine.overhead_mb);
            if room >= needed {
                let members = self.members(look, Some(&machine.machine_id)).await?;
                sites.push(Site { target: Target::Own(machine.machine_id), members, memory: Some((room, needed)) });
            }
        }
        if self.may_buy(look.server).await? {
            sites.push(self.elsewhere(look, Target::Cloud).await?);
        }
        if sites.is_empty() {
            // Nothing fits anywhere: the wake says what is missing.
            sites.push(self.elsewhere(look, Target::Placed).await?);
        }
        Ok(sites)
    }

    /// The machine the server is on.
    async fn current(&self, look: &Look<'_>) -> Result<Site> {
        let machine_id = look.server.machine_id.as_deref();
        let machine = match machine_id {
            Some(id) => self.machines().get(id).await?,
            None => None,
        };
        let known = machine.filter(|machine| machine.facts.memory_mb() > 0);
        let room = known.map(|machine| usable_mb(machine.facts.memory_mb(), machine.facts.runtime));
        let memory = room.map(|room| (room, container_memory_mb(look.server.memory_mb)));
        Ok(Site { target: Target::Current, members: self.members(look, machine_id).await?, memory })
    }

    /// A machine that has room, so only the limit counts.
    async fn elsewhere(&self, look: &Look<'_>, target: Target) -> Result<Site> {
        Ok(Site { target, members: self.members(look, None).await?, memory: None })
    }

    /// The other servers of the machine and of the limit, with what each does now.
    async fn members(&self, look: &Look<'_>, machine_id: Option<&str>) -> Result<Vec<Member>> {
        let mut servers = match machine_id {
            Some(id) => self.servers().placed_on(id).await?,
            None => Vec::new(),
        };
        for id in look.under_limit {
            if !servers.iter().any(|server| &server.id == id) {
                servers.extend(self.servers().find(id).await?);
            }
        }
        servers.retain(|server| server.id != look.server.id);
        let owner = &look.server.owner_id;
        let open_swap = look.limit.is_some_and(|limit| limit.open_swap);
        let mut members = Vec::new();
        for server in servers {
            let limited = look.under_limit.contains(&server.id);
            let member = self.member(server, machine_id, owner).await?;
            members.push(Member { limited, may_stop: member.may_stop || (limited && open_swap), ..member });
        }
        Ok(members)
    }

    /// Every server placed on the machine, whoever owns it.
    pub(super) async fn on_machine(&self, machine_id: &str) -> Result<Vec<Member>> {
        let mut members = Vec::new();
        for server in self.servers().placed_on(machine_id).await? {
            let owner = server.owner_id.clone();
            members.push(self.member(server, Some(machine_id), &owner).await?);
        }
        Ok(members)
    }

    /// The servers `ids` of a limit.
    pub(super) async fn under_limit(&self, ids: &[String]) -> Result<Vec<Member>> {
        let mut members = Vec::new();
        for id in ids {
            let Some(server) = self.servers().find(id).await? else { continue };
            let owner = server.owner_id.clone();
            members.push(Member { limited: true, ..self.member(server, None, &owner).await? });
        }
        Ok(members)
    }

    /// `server` beside one of `owner` that starts on `machine_id`.
    async fn member(&self, server: Server, machine_id: Option<&str>, owner: &str) -> Result<Member> {
        let run = self.servers().run(&server, self.machines()).await?;
        let here = machine_id.is_some() && server.machine_id.as_deref() == machine_id;
        Ok(Member {
            memory_mb: if here { container_memory_mb(server.memory_mb) } else { 0 },
            limited: false,
            holding: self.holding(&server, run.as_ref()),
            may_stop: self.by.can(Capability::ServerPower, &server, owner),
            may_see: self.by.can(Capability::ServerView, &server, owner),
            id: server.id,
            name: server.name,
        })
    }

    /// The owner's machines offered to automatic placement, without the one the server would leave.
    async fn candidates(&self, server: &Server, home: Option<&str>) -> Result<Vec<OwnMachine>> {
        let mut own = self.servers().own_candidates(server, self.machines()).await?;
        own.retain(|machine| home != Some(machine.machine_id.as_str()));
        Ok(own)
    }

    /// Whether this start may create a cloud machine, and there is an account to create it in.
    async fn may_buy(&self, server: &Server) -> Result<bool> {
        Ok(self.by.may_create(server) && self.machines().can_provision(&server.owner_id).await?)
    }
}
