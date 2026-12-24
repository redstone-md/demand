//! A player knocked on a bridge while its server slept: start the server through the usual start path, or,
//! when it cannot start where it is, wake it through the on-demand cycle, which places it and restores its backup;
//! a cloud machine is created only when the bridge allows it. A knock during a stop, backup or restore waits for
//! its end, and one within a minute of the last start for that minute.

use std::time::Duration;

use async_trait::async_trait;
use demand_protocol::v1::BridgeState;
use voltrs::{Result, log};

use super::BridgeService;
use super::knock::{KnockSteps, Outcome, Standing};
use crate::app::now_ms;
use crate::bridges::domain::{Bridge, Knock, bridge_state, knock};
use crate::jobs::Jobs;
use crate::jobs::domain::Job;
use crate::lifecycle::Lifecycle;
use crate::machines::domain::RunPhase;
use crate::moves::Moves;
use crate::notifications::Notifications;
use crate::room::Room;
use crate::room::application::{Launch, Started, Starter};
use crate::saves::Saves;
use crate::servers::domain::Server;
use crate::storage::Storage;

/// Who the console names for a start a player's join caused.
const ACTOR: &str = "Bridge";
const POLL: Duration = Duration::from_secs(1);
/// How long a started server may take to show up before its machine may sleep again.
const REPORT_LIMIT: Duration = Duration::from_secs(60);

/// One server behind its bridge, as its players' knocks see and start it.
struct Live<'a> {
    service: &'a BridgeService,
    server: &'a Server,
    bridge: &'a Bridge,
}

#[async_trait]
impl KnockSteps for Live<'_> {
    async fn standing(&self) -> Result<Standing> {
        self.service.standing(self.server, self.bridge).await
    }

    async fn start(&self) -> Result<()> {
        let (service, server) = (self.service, self.server);
        // The owner set the bridge up, so a knock makes room for the server as they would.
        let by = starter(self.bridge.create_machine);
        let id = &server.id;
        match service.app()?.state::<Room>().service.start(server, by).await? {
            Started::Now(Launch::Started) => log::info(&format!("server {id} woken by a player on its bridge")),
            Started::Now(Launch::Waking) => {
                log::info(&format!("server {id}: a player on its bridge started its machine's creation"));
            }
            Started::AfterStopping(others) => {
                log::info(&format!("server {id} woken by a player on its bridge, once {} stopped", others.join(", ")));
            }
        }
        service.lock_joined().insert(server.id.clone());
        service.app()?.state::<Notifications>().service.player_woke(id);
        Ok(())
    }
}

/// A start a player's join causes.
fn starter(create_machine: bool) -> Starter {
    Starter { name: ACTOR.into(), actor: None, create_machine, restart: None }
}

impl BridgeService {
    /// What a knock on `server` meets now.
    pub(super) async fn standing(&self, server: &Server, bridge: &Bridge) -> Result<Standing> {
        let (servers, machines) = (self.servers()?, self.machines()?);
        let run = servers.run(server, &machines).await?;
        if bridge_state(run.as_ref()) != BridgeState::Sleeping {
            return Ok(Standing::Up);
        }
        if self.app()?.state::<Lifecycle>().ondemand.not_releasing(&server.id).is_err() {
            // Where it may start is decided once it is released.
            return Ok(Standing::Saving);
        }
        if self.app()?.state::<Saves>().service.not_moving(&server.id).is_err() {
            return Ok(Standing::Saving);
        }
        let storage = &self.app()?.state::<Storage>().service;
        if run.is_some_and(|run| run.phase == RunPhase::Stopping)
            || storage.as_ref().is_some_and(|storage| storage.busy(&server.id))
        {
            return Ok(Standing::Saving);
        }
        if !bridge.wakes {
            return Ok(Standing::Refused("its owner starts it by hand"));
        }
        if self.app()?.state::<Moves>().service.waits_for_owner(server).await? {
            return Ok(Standing::Refused("its machine is off, and only its owner may start it from an older copy"));
        }
        let spends = self.app()?.state::<Room>().service.needs_cloud(server, starter(true)).await?;
        Ok(match knock(spends, bridge.create_machine) {
            Knock::Refuse => Standing::Refused("it needs a cloud machine and its bridge may not create one"),
            Knock::Start | Knock::CreateMachine => Standing::Down,
        })
    }

    /// Starts `server_id`, now or once its world is saved, if `machine_id` is its bridge and no bridge started
    /// it in the last minute. Anything else is dropped: the bridge only reports a knock.
    pub(super) async fn wake(&self, machine_id: &str, server_id: &str) -> Result<()> {
        let bridge = self.bridges.get(server_id).await?;
        let Some(bridge) = bridge.filter(|bridge| bridge.machine_id == machine_id) else {
            log::warn(&format!(
                "machine {machine_id} asked to start server {server_id}, which it is not the bridge of"
            ));
            return Ok(());
        };
        let Some(server) = self.servers()?.find(server_id).await? else { return Ok(()) };
        let steps = Live { service: self, server: &server, bridge: &bridge };
        match self.knocks.knock(server_id, now_ms(), &steps).await? {
            Outcome::Refused(why) => log::info(&format!("server {server_id} not woken: {why}")),
            Outcome::TooSoon(wait) => {
                self.app()?.state::<Jobs>().service.begin(&Job::knock(server_id)).await;
                let wait = Duration::from_millis(u64::try_from(wait).unwrap_or(0));
                let id = server_id.to_owned();
                self.spawn(format!("delayed wake of server {id}"), move |me| async move {
                    tokio::time::sleep(wait).await;
                    me.settle(&id).await
                });
            }
            Outcome::Remembered => {
                self.app()?.state::<Jobs>().service.begin(&Job::knock(server_id)).await;
                log::info(&format!("server {server_id} starts for a player once its world is saved"));
                self.push_bridges(machine_id).await;
            }
            // For a server already up the bridge's view is stale; the push corrects it.
            Outcome::Started | Outcome::AlreadyUp => self.push_bridges(machine_id).await,
        }
        Ok(())
    }

    /// Whether a player's knock waits for the server's world to be saved.
    pub fn knock_waits(&self, server_id: &str) -> bool {
        self.knocks.waits(server_id, now_ms())
    }

    /// A knock that waited when Demand was restarted counts as one made now.
    pub async fn knock_again(&self, server_id: &str) -> Result<()> {
        let Some(bridge) = self.bridges.get(server_id).await? else { return Ok(()) };
        self.wake(&bridge.machine_id, server_id).await
    }

    /// What a waiting knock waited for may have ended: starts the server if so, and keeps its machine from
    /// sleeping until the agent reports the start.
    pub(super) async fn settle(&self, server_id: &str) -> Result<()> {
        if !self.knocks.waits(server_id, now_ms()) {
            return Ok(());
        }
        let Some(bridge) = self.bridges.get(server_id).await? else { return Ok(()) };
        let Some(server) = self.servers()?.find(server_id).await? else { return Ok(()) };
        let steps = Live { service: self, server: &server, bridge: &bridge };
        let started = self.knocks.settle(server_id, now_ms(), &steps).await;
        if !self.knocks.waits(server_id, now_ms()) {
            self.app()?.state::<Jobs>().service.end(&Job::knock_id(server_id)).await;
        }
        if !started? {
            return Ok(());
        }
        self.push_bridges(&bridge.machine_id).await;
        let machines = self.machines()?;
        let reported = async {
            while bridge_state(self.servers()?.run(&server, &machines).await?.as_ref()) == BridgeState::Sleeping {
                tokio::time::sleep(POLL).await;
            }
            Ok(())
        };
        tokio::time::timeout(REPORT_LIMIT, reported).await.unwrap_or(Ok(()))
    }

    /// The owner started or stopped the server by hand: no knock decides about it any more.
    pub fn owner_decided(&self, server_id: &str) {
        self.knocks.forget(server_id);
        self.lock_joined().remove(server_id);
        self.lock_called_back().remove(server_id);
    }

    /// Whether the server runs because a player joined.
    pub fn started_by_join(&self, server_id: &str) -> bool {
        self.lock_joined().contains(server_id)
    }

    pub(super) fn lock_joined(&self) -> std::sync::MutexGuard<'_, std::collections::HashSet<String>> {
        self.joined.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}
