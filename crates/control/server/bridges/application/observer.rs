//! Agent sessions, as bridges follow them. Each event runs in its own task: the gateway must not wait for
//! the database.

use std::future::Future;
use std::sync::Arc;

use voltrs::{Result, log};

use super::BridgeService;
use crate::machines::application::AgentObserver;

impl BridgeService {
    fn spawn<F, Fut>(&self, what: String, work: F)
    where
        F: FnOnce(Arc<BridgeService>) -> Fut + Send + 'static,
        Fut: Future<Output = Result<()>> + Send,
    {
        let Some(me) = self.me.upgrade() else { return };
        tokio::spawn(async move {
            if let Err(error) = work(me).await {
                log::error(&format!("bridges, {what}: {}", error.message()));
            }
        });
    }
}

impl AgentObserver for BridgeService {
    fn session_ready(&self, machine_id: &str) {
        let id = machine_id.to_owned();
        self.spawn(format!("machine {id} connected"), |me| async move { me.machine_connected(&id).await });
    }

    fn session_ended(&self, machine_id: &str) {
        let id = machine_id.to_owned();
        self.spawn(format!("machine {id} disconnected"), |me| async move { me.machine_disconnected(&id).await });
    }

    fn phase_changed(&self, _machine_id: &str, server_id: &str) {
        let id = server_id.to_owned();
        self.spawn(format!("server {id}"), |me| async move { BridgeService::phase_changed(&me, &id).await });
    }

    fn wake_requested(&self, machine_id: &str, server_id: &str) {
        let (machine, server) = (machine_id.to_owned(), server_id.to_owned());
        self.spawn(format!("wake of server {server}"), |me| async move { me.wake(&machine, &server).await });
    }
}
