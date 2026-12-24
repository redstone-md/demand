//! Use cases of notifications: owners connect channels, other modules tell what happened, and the messages go
//! out in the background, so nothing that is reported ever waits for them.

mod budget;
mod channels;
mod chat;
mod delivery;
#[cfg(test)]
mod tests;
mod watch;
mod world;

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock, Weak};
use std::time::{Duration, Instant};

use voltrs::{Error, Result, log};

pub use chat::Search;
pub use world::{Credits, Subject, World};

use super::domain::{ChannelRepository, Event, MarkRepository};
use super::infrastructure::{Discord, Telegram};
use crate::clouds::application::Sealer;
use watch::Watch;

/// Takes events from other modules. Returns at once and never fails, so it can be called from anywhere.
pub trait Notifier: Send + Sync {
    fn tell(&self, event: Event);
}

/// How long things take; tests use shorter ones.
#[derive(Clone)]
pub struct Timing {
    /// A machine that is back within this time was never away.
    pub grace: Duration,
    /// Between the tries of one message.
    pub retries: Vec<Duration>,
}

impl Default for Timing {
    fn default() -> Self {
        let retries = [5, 30, 120, 600].map(Duration::from_secs).to_vec();
        Self { grace: Duration::from_secs(5 * 60), retries }
    }
}

pub struct NotificationService {
    channels: Arc<dyn ChannelRepository>,
    marks: Arc<dyn MarkRepository>,
    /// `None` when the instance's master key cannot be loaded.
    sealer: Option<Sealer>,
    telegram: Telegram,
    discord: Discord,
    app_url: String,
    timing: Timing,
    /// Set at start: the other modules, as this one sees them.
    world: OnceLock<Arc<dyn World>>,
    /// Checking when an event was last sent and recording it now is one step.
    admitting: tokio::sync::Mutex<()>,
    /// A channel gets its messages one after another.
    lanes: Mutex<HashMap<String, Arc<tokio::sync::Mutex<()>>>>,
    watch: Watch,
    /// Servers a player woke, until they are ready.
    woken: Mutex<HashMap<String, Instant>>,
    me: Weak<NotificationService>,
}

impl NotificationService {
    pub fn new<R: ChannelRepository + MarkRepository + 'static>(
        store: Arc<R>,
        sealer: Option<Sealer>,
        (telegram, discord): (Telegram, Discord),
        app_url: String,
        timing: Timing,
    ) -> Arc<Self> {
        Arc::new_cyclic(|me| Self {
            channels: store.clone(),
            marks: store,
            sealer,
            telegram,
            discord,
            app_url,
            timing,
            world: OnceLock::new(),
            admitting: tokio::sync::Mutex::default(),
            lanes: Mutex::default(),
            watch: Watch::default(),
            woken: Mutex::default(),
            me: me.clone(),
        })
    }

    pub fn attach(&self, world: Arc<dyn World>) {
        let _ = self.world.set(world);
    }

    fn world(&self) -> Result<&Arc<dyn World>> {
        self.world.get().ok_or_else(|| Error::internal("notifications are not started yet"))
    }

    fn sealer(&self) -> Result<&Sealer> {
        self.sealer.as_ref().ok_or_else(|| {
            Error::internal(
                "Notifications are off on this instance: its master key cannot be loaded. See the server log.",
            )
        })
    }
}

impl Notifier for NotificationService {
    fn tell(&self, event: Event) {
        let Some(me) = self.me.upgrade() else { return };
        tokio::spawn(async move {
            if let Err(error) = me.deliver(&event).await {
                log::error(&format!("notification {} not sent: {}", event.key(), error.message()));
            }
        });
    }
}
