//! The real version of each bridged Minecraft server, learned by pinging it while it runs, so the
//! sleeping status shows the same version and protocol the server itself would.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use anyhow::{Context, Result};
use tokio::io::{AsyncRead, AsyncWrite};

/// A server's version name and protocol number, as its own status answer gave them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Version {
    pub name: String,
    pub protocol: i32,
}

/// Versions by server id. Kept in memory: after a restart the first sleeping status echoes the client's
/// protocol until the server runs again.
#[derive(Clone, Default)]
pub struct Versions {
    known: Arc<Mutex<HashMap<String, Version>>>,
}

impl Versions {
    pub fn get(&self, server_id: &str) -> Option<Version> {
        self.lock().get(server_id).cloned()
    }

    /// Asks the running server over `stream` and keeps its answer.
    pub async fn learn<S: AsyncRead + AsyncWrite + Unpin>(&self, server_id: &str, stream: &mut S) -> Result<()> {
        let response = craftping::tokio::ping(stream, "localhost", 25565, craftping::PROTOCOL_VERSION_NOT_SET)
            .await
            .context("the server did not answer the status request")?;
        let version = Version { name: response.version, protocol: response.protocol };
        self.lock().insert(server_id.to_owned(), version);
        Ok(())
    }

    /// Drops servers that are no longer bridged here.
    pub fn retain(&self, keep: impl Fn(&str) -> bool) {
        self.lock().retain(|id, _| keep(id));
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<String, Version>> {
        self.known.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}
