//! Holding Minecraft's world still while its files are read.

use std::time::Duration;

use anyhow::{Context, Result, bail};

use super::{NO_RUNTIME, Supervisor, lock};
use crate::session::log;

/// A large world on a slow disk takes its time to be written.
const FLUSHED_WITHIN: Duration = Duration::from_secs(60);
/// Every version says one of these after `save-all flush`.
const FLUSHED: [&str; 2] = ["Saved the game", "Saved the world"];

impl Supervisor {
    /// Writes the world out and pauses saving; on an error saving goes on as before.
    pub(super) async fn pause_saving(&self, id: &str) -> Result<()> {
        let paused = self.flush(id).await;
        if paused.is_err() {
            self.resume_saving(id).await;
        }
        paused
    }

    async fn flush(&self, id: &str) -> Result<()> {
        let runtime = self.inner.runtime.as_ref().context(NO_RUNTIME)?;
        runtime.send(id, "save-off").await?;
        let mark = lock(&self.inner.output).mark(id);
        runtime.send(id, "save-all flush").await?;
        let deadline = tokio::time::Instant::now() + FLUSHED_WITHIN;
        while !lock(&self.inner.output).said_since(id, mark, &FLUSHED) {
            if tokio::time::Instant::now() > deadline {
                bail!("the server did not write its world out in time");
            }
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
        Ok(())
    }

    pub(super) async fn resume_saving(&self, id: &str) {
        let Some(runtime) = &self.inner.runtime else { return };
        // A server that stopped meanwhile saved its world on the way out and starts with saving on.
        if let Err(error) = runtime.send(id, "save-on").await {
            log(&format!("server {id}: cannot turn saving on again: {error:#}"));
        }
    }
}
