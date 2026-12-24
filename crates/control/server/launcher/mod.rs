//! The players' launcher: Demand answers Relic, which installs the right mods, signs players in and joins them to
//! the servers. See `docs/domains/launcher.md`.

pub mod application;
pub mod domain;
mod infrastructure;
pub mod presentation;

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use voltrs::{App, AppHandle, log};

use crate::app::{Module, Services};
use crate::clouds::application::Sealer;
use crate::servers::Servers;
use application::LauncherService;

/// How often servers are checked for changed files.
const EVERY: Duration = Duration::from_secs(120);
/// Agents connect again within this after a start of Demand.
const SETTLE: Duration = Duration::from_secs(20);

/// The launcher service, registered as one piece of state: `ctx.state::<Launcher>()`.
pub struct Launcher {
    pub service: Arc<LauncherService>,
}

pub struct LauncherModule;

#[async_trait::async_trait]
impl Module for LauncherModule {
    fn name(&self) -> &'static str {
        "launcher"
    }

    #[cfg(feature = "sql")]
    fn migrations(&self) -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
        infrastructure::migrations()
    }

    fn register(&self, app: App, services: &Services) -> App {
        let config = &services.config;
        let sealer = Sealer::load(config.master_key.as_deref(), Path::new(&config.master_key_file))
            .inspect_err(|error| log::error(&format!("players' skins cannot be signed: {}", error.message())))
            .ok();
        let service = LauncherService::new(
            crate::auth::accounts(services),
            infrastructure::records(services),
            sealer,
            infrastructure::Store::new(config.launcher_dir.clone().into()),
            config.app_url.clone(),
        );
        let started = service.clone();
        app.state(Launcher { service }).task(run).on_start(move |app| {
            let service = started.clone();
            async move {
                app.state::<Servers>().service.set_launcher(service.clone());
                service.attach(app);
                Ok(())
            }
        })
    }
}

async fn run(app: AppHandle) {
    let service = app.state::<Launcher>().service.clone();
    let mut wait = SETTLE;
    loop {
        tokio::select! {
            () = app.stopping() => return,
            () = tokio::time::sleep(wait) => {}
        }
        wait = EVERY;
        if let Err(error) = service.refresh().await {
            log::warn(&format!("the launcher's files were not checked: {error}"));
        }
    }
}
