//! Deleting a server from this machine: its container, its data and its install marker.

use super::{Supervisor, lock, status};
use crate::session::log;
use demand_protocol::v1::ServerPhase;

impl Supervisor {
    /// Stops the server at once and deletes its data.
    pub fn remove(&self, id: String) {
        let supervisor = self.clone();
        lock(&self.inner.removed).insert(id.clone());
        tokio::spawn(async move {
            let result = async {
                if let Some(runtime) = &supervisor.inner.runtime {
                    runtime.discard(&id).await?;
                }
                let data = supervisor.data(&id)?;
                if tokio::fs::try_exists(&data).await? {
                    tokio::fs::remove_dir_all(&data).await?;
                }
                let _ = tokio::fs::remove_file(supervisor.marker(&id)?).await;
                anyhow::Ok(())
            };
            match result.await {
                Ok(()) => {
                    lock(&supervisor.inner.statuses).remove(&id);
                    lock(&supervisor.inner.output).forget(&id);
                    lock(&supervisor.inner.crashes).remove(&id);
                    let _ = supervisor.inner.updates.send(status(&id, ServerPhase::Removed, ""));
                }
                Err(error) => log(&format!("server {id}: cannot remove: {error:#}")),
            }
        });
    }

    /// Forgets an earlier removal: control places a released server here again by starting or restoring it.
    pub(super) fn revive(&self, id: &str) {
        lock(&self.inner.removed).remove(id);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use demand_protocol::v1::{ServerPhase, ServerSpec, agent_message};
    use tokio::sync::mpsc;

    use super::super::{Inner, Supervisor};
    use demand_agent::bridge::proxy::ProxiedPorts;

    #[tokio::test]
    async fn a_server_started_again_after_its_removal_reports_its_status() {
        let root = std::env::temp_dir().join(format!("demand-removal-{}", std::process::id()));
        let (updates, mut receiver) = mpsc::unbounded_channel();
        let (console, _console) = mpsc::channel(1);
        let inner = Inner {
            runtime: None,
            root: root.join("servers"),
            cache: root.join("cache"),
            statuses: Mutex::default(),
            stops: Mutex::default(),
            halted: Mutex::default(),
            removed: Mutex::default(),
            backups: Mutex::default(),
            launching: Mutex::default(),
            tokens: Mutex::default(),
            output: Mutex::default(),
            crashes: Mutex::default(),
            updates,
            console,
            proxied: ProxiedPorts::default(),
        };
        let supervisor = Supervisor { inner: Arc::new(inner) };
        supervisor.remove("s1".into());
        assert_eq!(next_phase(&mut receiver).await, ServerPhase::Removed);
        supervisor.start(ServerSpec { id: "s1".into(), ..ServerSpec::default() });
        // Without a runtime the start fails at once; what matters is that the failure is reported.
        assert_eq!(next_phase(&mut receiver).await, ServerPhase::Failed);
        let _ = std::fs::remove_dir_all(&root);
    }

    async fn next_phase(receiver: &mut mpsc::UnboundedReceiver<agent_message::Body>) -> ServerPhase {
        let wait = tokio::time::timeout(std::time::Duration::from_secs(5), receiver.recv());
        match wait.await.expect("a status in time").expect("the channel open") {
            agent_message::Body::ServerStatus(status) => status.phase(),
            _ => panic!("not a status"),
        }
    }
}
