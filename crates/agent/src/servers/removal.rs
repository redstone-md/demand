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
                    let _ = supervisor.inner.updates.send(status(&id, ServerPhase::Removed, ""));
                }
                Err(error) => log(&format!("server {id}: cannot remove: {error:#}")),
            }
        });
    }
}
