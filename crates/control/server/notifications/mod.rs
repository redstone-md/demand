//! Notifications: tells the owner in Telegram and Discord when something happens to their servers and machines.
//! See `docs/domains/notifications.md`.

pub mod application;
mod domain;
mod infrastructure;
pub(crate) mod presentation;

use std::path::Path;
use std::sync::Arc;

use voltrs::{App, log};

use crate::app::{Module, Services};
use crate::clouds::Clouds;
use crate::clouds::application::Sealer;
use crate::machines::Machines;
use crate::storage::Storage;
use application::{NotificationService, Timing};
use infrastructure::{AppWorld, Discord, Telegram};

pub use application::Notifier;
pub use domain::{Event, What};

/// The notification services, registered as one piece of state: `ctx.state::<Notifications>()`.
pub struct Notifications {
    pub service: Arc<NotificationService>,
}

pub struct NotificationsModule;

#[async_trait::async_trait]
impl Module for NotificationsModule {
    fn name(&self) -> &'static str {
        "notifications"
    }

    #[cfg(feature = "sql")]
    fn migrations(&self) -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
        infrastructure::migrations()
    }

    fn register(&self, app: App, services: &Services) -> App {
        let config = &services.config;
        let sealer = Sealer::load(config.master_key.as_deref(), Path::new(&config.master_key_file))
            .inspect_err(|error| log::error(&format!("notifications are off: {}", error.message())))
            .ok();
        let service = NotificationService::new(
            infrastructure::store(services),
            sealer,
            (Telegram::new(None), Discord::new(None)),
            config.app_url.clone(),
            Timing::default(),
        );
        let started = service.clone();
        app.state(Notifications { service })
            .on_start(move |app| {
                let service = started.clone();
                async move {
                    app.state::<Machines>().service.add_agent_observer(service.clone());
                    if let Some(clouds) = &app.state::<Clouds>().service {
                        clouds.set_notifier(service.clone());
                    }
                    if let Some(storage) = &app.state::<Storage>().service {
                        storage.set_notifier(service.clone());
                    }
                    service.attach(Arc::new(AppWorld::new(app)));
                    Ok(())
                }
            })
            .task(infrastructure::run)
    }
}
