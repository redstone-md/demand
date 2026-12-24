//! The Restart button: stop, the backup after it if the server takes one, then a start. It runs here and not
//! in the page, so leaving the page does not leave the server stopped, and Minecraft players wait at the bridge.

use std::collections::HashMap;
use std::sync::atomic::Ordering;
use std::sync::{MutexGuard, PoisonError};
use std::time::Duration;

use voltrs::{Error, Result, log};

use super::RestartService;
use super::restart::storage_busy;
use crate::bridges::Bridges;
use crate::jobs::Jobs;
use crate::jobs::domain::{Job, JobKind};
use crate::machines::Machines;
use crate::machines::domain::{ConsoleEvent, RunPhase};
use crate::room::Room;
use crate::room::application::Starter;
use crate::servers::Servers;
use crate::servers::domain::Server;

const POLL: Duration = Duration::from_millis(500);
/// The agent ends a game that does not stop by itself well before this.
const STOP_LIMIT: Duration = Duration::from_secs(5 * 60);

impl RestartService {
    /// Restarts a running server in the background. An earlier restart on its way gives way to this one.
    pub fn again(&self, server: Server, by: Starter) -> Result<()> {
        let me = self.me.upgrade().ok_or_else(|| Error::internal("restarts are not started yet"))?;
        let number = self.numbers.fetch_add(1, Ordering::Relaxed);
        self.lock_planned().insert(server.id.clone(), number);
        tokio::spawn(async move {
            let id = server.id.clone();
            let Some(app) = me.app.get() else { return };
            let job = Job::start(JobKind::Restart, &id, &by);
            if let Err(error) = app.state::<Jobs>().service.keep(job, me.stop_and_start(server, number, by)).await {
                log::error(&format!("server {id} not restarted: {}", error.message()));
            }
            me.lock_planned().retain(|server_id, planned| *server_id != id || *planned != number);
        });
        Ok(())
    }

    async fn stop_and_start(&self, server: Server, number: u64, by: Starter) -> Result<()> {
        let Some(app) = self.app.get() else { return Ok(()) };
        let machines = &app.state::<Machines>().service;
        let servers = &app.state::<Servers>().service;
        let Some(machine_id) = server.machine_id.clone() else { return Ok(()) };
        // Its cloud machine must not fall asleep between the stop and the start.
        let _awake = machines.hold(&machine_id);
        let bridges = &app.state::<Bridges>().service;
        bridges.call_back(&server).await;
        servers.stop(&server, false, machines).await?;
        servers.note(&server, machines, ConsoleEvent::Stop, &by.name);
        let down = async {
            loop {
                let run = machines.live().server_run(&machine_id, &server.id).flatten();
                if run.is_none_or(|run| matches!(run.phase, RunPhase::Offline | RunPhase::Failed)) {
                    return;
                }
                tokio::time::sleep(POLL).await;
            }
        };
        tokio::time::timeout(STOP_LIMIT, down)
            .await
            .map_err(|_| Error::bad_request("The server did not stop in time."))?;
        while self.is_planned(&server.id, number) && storage_busy(app, &server.id) {
            tokio::time::sleep(POLL).await;
        }
        if !self.is_planned(&server.id, number) {
            return Ok(());
        }
        // Its settings may have changed meanwhile.
        let Some(server) = servers.find(&server.id).await? else { return Ok(()) };
        app.state::<Room>().service.start(&server, by).await?;
        Ok(())
    }

    pub(super) fn planned(&self, server_id: &str) -> bool {
        self.lock_planned().contains_key(server_id)
    }

    fn is_planned(&self, server_id: &str, number: u64) -> bool {
        self.lock_planned().get(server_id) == Some(&number)
    }

    pub(super) fn lock_planned(&self) -> MutexGuard<'_, HashMap<String, u64>> {
        self.planned.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
