//! What a running server uses now, for the live figures on its page.

use voltrs::prelude::*;

use super::access::server_for;
use crate::access::domain::Capability;
use crate::auth::presentation::guards::signed_in;
use crate::machines::Machines;
use crate::machines::domain::UsagePoint;

#[model]
pub struct ReadUsage {
    pub id: String,
    /// The `at` of the last point the caller has; leave it out for all of the last ten minutes.
    pub after: Option<i64>,
}

#[model]
#[derive(Default)]
pub struct UsageView {
    /// Oldest first; none while the server does not run.
    pub points: Vec<UsagePoint>,
    /// The points replace those the caller has instead of following them.
    pub reset: bool,
    /// The agent on the server's machine is too old to measure servers.
    pub outdated: bool,
    /// How many CPUs the machine has; the server may use all of them.
    pub cpus: Option<u32>,
    /// The server is killed when it needs more.
    pub memory_limit_bytes: Option<u64>,
    /// The size of the server's files, measured about once a minute.
    pub disk_bytes: Option<u64>,
    /// What is left on the machine's disk.
    pub disk_free_bytes: Option<u64>,
}

#[action(guard = signed_in)]
async fn read_usage(ctx: Ctx, input: ReadUsage) -> Result<UsageView> {
    let server = server_for(&ctx, &input.id, Capability::ServerView).await?;
    let Some(machine) = server.machine_id.as_deref() else {
        return Ok(UsageView { reset: true, ..UsageView::default() });
    };
    let live = ctx.state::<Machines>().service.live();
    let status = live.status(machine);
    let usage = live.usage(machine, &server.id, input.after);
    Ok(UsageView {
        points: usage.points,
        reset: usage.reset,
        outdated: live.lacks_usage(machine),
        cpus: status.as_ref().map(|status| status.cpus()).filter(|cpus| *cpus > 0),
        memory_limit_bytes: usage.memory_limit_bytes,
        disk_bytes: usage.disk_bytes,
        disk_free_bytes: status.and_then(|status| status.last).map(|beat| beat.disk_available_bytes),
    })
}
