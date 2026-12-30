//! Streams the game machine opens itself, to leave for Steam from the bridge's address.

use std::collections::BTreeMap;
use std::io;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use tokio_yamux::{Control, StreamHandle};

use super::Links;
use crate::bridge::link::wire::{self, Leaving};

/// The bridge first connects to Steam, then answers.
const OPEN_TIMEOUT: Duration = Duration::from_secs(10);

/// The links to one bridge that are up, by when they came up.
#[derive(Clone, Default)]
pub(super) struct Controls(Arc<Mutex<BTreeMap<u64, Control>>>);

/// Takes the link off the list when it ends.
pub(super) struct Open {
    controls: Controls,
    serial: u64,
}

impl Controls {
    pub fn add(&self, control: Control) -> Open {
        let mut up = self.lock();
        let serial = up.keys().last().map_or(0, |last| last + 1);
        up.insert(serial, control);
        Open { controls: self.clone(), serial }
    }

    fn lock(&self) -> MutexGuard<'_, BTreeMap<u64, Control>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Drop for Open {
    fn drop(&mut self) {
        self.controls.lock().remove(&self.serial);
    }
}

impl Links {
    /// Connects to `host` from the bridge in front of the server; `None` when no other machine is its bridge.
    /// Fails while no link is up, since the server would be known by a wrong address otherwise.
    pub async fn leave(&self, server_id: &str, host: &str, port: u16) -> Option<io::Result<StreamHandle>> {
        // Read first: after it, a missing bridge means that there is none.
        let told = self.told.load(Ordering::Acquire);
        let controls = self.bridges.lock().unwrap_or_else(PoisonError::into_inner).values().find_map(|bridge| {
            let targets = bridge.targets.read().unwrap_or_else(PoisonError::into_inner);
            targets.contains_key(server_id).then(|| bridge.controls.clone())
        });
        let Some(controls) = controls else {
            return (!told).then(|| Err(io::Error::new(io::ErrorKind::NotConnected, "the bridges are not known yet")));
        };
        let leaving = Leaving { server_id: server_id.to_owned(), host: host.to_owned(), port };
        Some(open(controls, leaving).await)
    }
}

async fn open(controls: Controls, leaving: Leaving) -> io::Result<StreamHandle> {
    // The newest first: an older one may be dying.
    let links: Vec<Control> = controls.lock().values().rev().cloned().collect();
    let opened = async {
        let mut failure = io::Error::new(io::ErrorKind::NotConnected, "no link to the bridge is up");
        for mut control in links {
            let Ok(mut stream) = control.open_stream().await else { continue };
            match wire::open(&mut stream, &leaving.encode()).await {
                Ok(()) => return Ok(stream),
                // The bridge answered, and would say the same over another link.
                Err(error) if error.kind() == io::ErrorKind::ConnectionRefused => return Err(error),
                Err(error) => failure = error,
            }
        }
        Err(failure)
    };
    tokio::time::timeout(OPEN_TIMEOUT, opened).await.unwrap_or_else(|_| Err(io::ErrorKind::TimedOut.into()))
}
