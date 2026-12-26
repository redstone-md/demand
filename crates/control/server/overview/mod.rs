//! The overview page: a summary of every domain for the signed-in account. It owns no data of its own.

use voltrs::prelude::*;

use crate::app::Services;
use crate::auth::domain::User;
use crate::auth::presentation::guards::{current_actor, signed_in};
use crate::clouds::Clouds;
use crate::clouds::presentation::plan::SpendingView;
use crate::machines::Machines;
use crate::machines::presentation::view::MachineView;
use crate::servers::presentation::list::server_views;
use crate::servers::presentation::view::ServerView;
use crate::setup::Setup;
use crate::setup::presentation::{ChecklistView, checklist};
use crate::storage::Storage;

/// Servers the summary counts; the page lists the first few of them.
const COUNTED_SERVERS: u64 = 100;

/// Where worlds are backed up to, and which servers are left out.
#[model]
struct BackupSummary {
    targets: u32,
    /// Counted servers whose backups have a storage.
    protected: u32,
    /// Counted servers without one; their worlds have a single copy.
    unprotected: u32,
}

#[model]
struct DashboardPage {
    viewer: User,
    /// The viewer's address waits for a click on the link in an email. Without outgoing email there is no such link to ask for.
    confirm_email: bool,
    /// The newest servers the viewer may see, up to a fixed number.
    servers: Vec<ServerView>,
    total: u64,
    machines: Vec<MachineView>,
    backups: BackupSummary,
    /// The first things to do, for whoever set the instance up; `None` once closed, and for everyone else.
    checklist: Option<ChecklistView>,
    /// The viewer's own cloud spending; `None` without a cloud account.
    spending: Option<SpendingView>,
}

#[loader("/dashboard", guard = signed_in)]
async fn dashboard(ctx: Ctx) -> Result<DashboardPage> {
    let actor = current_actor(&ctx)?;
    if ctx.state::<Setup>().service.progress(actor.id()).await?.is_some() {
        return Err(redirect("/setup"));
    }
    let checklist = checklist(&ctx, &actor).await?;
    let (servers, total) = server_views(&ctx, &actor, 0, COUNTED_SERVERS).await?;
    let machines = ctx.state::<Machines>().service.list(&actor).await?.into_iter().map(MachineView::from).collect();
    let mut backups = BackupSummary { targets: 0, protected: 0, unprotected: 0 };
    if let Some(storage) = &ctx.state::<Storage>().service {
        backups.targets = u32::try_from(storage.targets(actor.id()).await?.len()).unwrap_or(u32::MAX);
        for server in &servers {
            if storage.has_target(&server.id).await? {
                backups.protected += 1;
            } else {
                backups.unprotected += 1;
            }
        }
    }
    let spending = match &ctx.state::<Clouds>().service {
        Some(clouds) if !clouds.accounts(&actor).await?.is_empty() => Some(clouds.spending(actor.id()).await?.into()),
        _ => None,
    };
    let confirm_email = !actor.user.email_verified && ctx.state::<Services>().mailer.sends();
    Ok(DashboardPage { viewer: actor.user, confirm_email, servers, total, machines, backups, checklist, spending })
}
