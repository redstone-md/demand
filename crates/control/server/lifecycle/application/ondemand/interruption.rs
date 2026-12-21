//! A spot machine its cloud takes back: within the two minutes' notice its servers are stopped and backed up,
//! then the machine sleeps, or is released where that is the server's policy. The disk stays either way, so a
//! backup that does not make it in time loses nothing.

use std::sync::Arc;

use voltrs::{Result, log};

use super::OnDemandService;
use super::release::ReleaseSteps;
use crate::app::now_ms;
use crate::machines::Machines;
use crate::machines::application::PreemptionObserver;
use crate::machines::domain::{ConsoleEvent, ConsoleLine, RunPhase};
use crate::servers::Servers;
use crate::servers::domain::{IdlePolicy, Server};
use crate::storage::Storage;

impl PreemptionObserver for OnDemandService {
    fn preempted(&self, machine_id: &str) {
        let Ok(me) = self.me() else { return };
        // The agent repeats the notice after a reconnect; one answer to it is enough.
        let Some(claim) = self.interrupting.take(machine_id) else { return };
        let machine_id = machine_id.to_owned();
        tokio::spawn(async move {
            if let Err(error) = me.vacate(&machine_id).await {
                log::error(&format!("machine {machine_id} interruption: {}", error.message()));
            }
            drop(claim);
        });
    }
}

impl OnDemandService {
    /// Stops and backs up everything that runs on the machine, all servers at once: the time is short.
    async fn vacate(self: Arc<Self>, machine_id: &str) -> Result<()> {
        let app = self.app()?.clone();
        let machines = &app.state::<Machines>().service;
        // Dropped at the end, which puts the machine to sleep once the last backup is done. Stopped by Demand,
        // it is also not started again by the cloud while nobody plays.
        let _awake = machines.hold(machine_id);
        let mut stops = tokio::task::JoinSet::new();
        for server in app.state::<Servers>().service.placed_on(machine_id).await? {
            let run = machines.live().server_run(machine_id, &server.id).flatten();
            if run.is_none_or(|run| matches!(run.phase, RunPhase::Offline | RunPhase::Failed)) {
                continue;
            }
            let line = ConsoleLine::system(now_ms(), ConsoleEvent::Reclaimed, String::new(), Some("Demand"));
            machines.live().console_note(machine_id, &server.id, line);
            if self.policy(&server).await? == IdlePolicy::Release && self.release(&server).await.is_ok() {
                continue;
            }
            let backs_up = match &app.state::<Storage>().service {
                Some(storage) => storage.has_target(&server.id).await?,
                None => false,
            };
            let live = self.live(app.clone(), &server, ("Demand", ConsoleEvent::Start), false).await?;
            let machine_id = machine_id.to_owned();
            stops.spawn(async move {
                if let Err(error) = save(&live, &server, &machine_id, backs_up).await {
                    log::error(&format!("server {} on a machine taken back: {}", server.id, error.message()));
                }
            });
        }
        while stops.join_next().await.is_some() {}
        Ok(())
    }
}

/// Stops the server cleanly, then backs it up if it has somewhere to.
pub async fn save<S: ReleaseSteps>(steps: &S, server: &Server, machine_id: &str, backs_up: bool) -> Result<()> {
    let guard = steps.hold(machine_id);
    steps.stop(server, machine_id).await?;
    if backs_up { steps.backup(server, machine_id, guard).await } else { Ok(()) }
}
