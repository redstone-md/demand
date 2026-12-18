//! The on-demand cycle: a server with nobody on it is released (backed up, its machine given back), and
//! a player's knock or the Start button wakes it again on a new machine with its backup restored.

mod journal;
mod live;
mod release;
#[cfg(test)]
mod tests;
mod wake;

use std::sync::{Arc, OnceLock, Weak};

use voltrs::{AppHandle, Error, Result, log};

use journal::Journal;
use live::Live;

use crate::auth::Auth;
use crate::games::Games;
use crate::lifecycle::domain::Activity;
use crate::servers::Servers;
use crate::servers::application::{WakeClaims, check_eula};
use crate::servers::domain::{IdlePolicy, Server};
use crate::storage::Storage;

pub struct OnDemandService {
    journal: Journal,
    /// Servers being released; a wake waits until the release ends.
    releasing: WakeClaims,
    /// Set at start: the other modules' services are read through it.
    app: OnceLock<AppHandle>,
    me: Weak<OnDemandService>,
}

impl OnDemandService {
    pub fn new() -> Arc<Self> {
        Arc::new_cyclic(|me| Self {
            journal: Journal::default(),
            releasing: WakeClaims::default(),
            app: OnceLock::new(),
            me: me.clone(),
        })
    }

    pub fn attach(&self, app: AppHandle) {
        let _ = self.app.set(app);
    }

    /// The latest wake or release of the server, with its stages.
    pub fn activity(&self, server_id: &str) -> Option<Activity> {
        self.journal.get(server_id)
    }

    /// About how many minutes a start of the server takes now: the rest of a wake in flight, or a whole
    /// wake for a server that has to be placed first. `None` for a plain start.
    pub fn minutes_left(&self, server_id: &str, needs_placement: bool) -> Option<u32> {
        self.journal.minutes_left(server_id, needs_placement)
    }

    /// What an idle stop does to this server: `IdlePolicy::effective` with its backup settings.
    pub async fn policy(&self, server: &Server) -> Result<IdlePolicy> {
        let storage = self.app()?.state::<Storage>().service.clone();
        let has_target = match storage {
            Some(storage) => storage.has_target(&server.id).await?,
            None => false,
        };
        Ok(IdlePolicy::effective(server.idle_policy, server.auto_placed, has_target))
    }

    /// Wakes a server that has to be placed first, in the background. Refused while another wake of the
    /// same server runs, so two knocks or clicks never create two machines.
    pub async fn wake(&self, server: &Server, actor: &str) -> Result<()> {
        let app = self.app()?.clone();
        if self.releasing.held(&server.id) {
            return Err(Error::conflict("This server is being backed up and released; start it when that ends."));
        }
        let egg = app.state::<Games>().catalog.egg(&server.egg_id).await?;
        if let Some(egg) = &egg {
            check_eula(server, egg)?;
        }
        let claim = app.state::<Servers>().service.claim_wake(&server.id);
        let claim = claim.ok_or_else(|| Error::conflict("This server is already being started."))?;
        let live = self.live(app, server, actor).await?;
        let (me, server) = (self.me()?, server.clone());
        tokio::spawn(async move {
            if let Err(error) = wake::wake(&live, &me.journal, claim, &server).await {
                log::error(&format!("wake of server {}: {}", server.id, error.message()));
            }
            // Bridges learn the server's state either way, so a failed wake does not stay "starting".
            live.moved(&server.id, None).await;
        });
        Ok(())
    }

    /// Releases an idle server in the background: stop, verified backup, then the machine goes.
    pub async fn release(&self, server: &Server) -> Result<()> {
        let app = self.app()?.clone();
        let claim = self.releasing.take(&server.id).ok_or_else(|| Error::conflict("The server is being released."))?;
        let live = self.live(app, server, "Demand").await?;
        let (me, server) = (self.me()?, server.clone());
        tokio::spawn(async move {
            let released = release::release(&live, &me.journal, &server).await;
            drop(claim);
            match released {
                Ok(()) => log::info(&format!("server {} released", server.id)),
                Err(error) => log::error(&format!("release of server {}: {}", server.id, error.message())),
            }
        });
        Ok(())
    }

    async fn live(&self, app: AppHandle, server: &Server, actor: &str) -> Result<Live> {
        let owner = app.state::<Auth>().accounts.find(&server.owner_id).await?.ok_or_else(Error::not_found)?;
        Ok(Live { app, owner, actor: actor.to_owned() })
    }

    fn app(&self) -> Result<&AppHandle> {
        self.app.get().ok_or_else(|| Error::internal("the lifecycle is not started yet"))
    }

    fn me(&self) -> Result<Arc<OnDemandService>> {
        self.me.upgrade().ok_or_else(|| Error::internal("the lifecycle is shutting down"))
    }
}
