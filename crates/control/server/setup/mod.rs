//! The first start of an instance: the one-time code that lets its owner make the first account, the wizard that
//! follows, and what each person has already been shown. See `docs/domains/setup.md`.

pub mod application;
pub mod command;
pub mod domain;
mod infrastructure;
pub mod presentation;

use std::sync::Arc;

use voltrs::App;

use crate::app::{Module, Services};
use crate::machines::Machines;
use application::SetupService;

/// The setup service, registered as one piece of state: `ctx.state::<Setup>()`.
pub struct Setup {
    pub service: Arc<SetupService>,
}

/// The service on its own, for the command line of a running instance.
pub(crate) fn service(services: &Services) -> Arc<SetupService> {
    let stores = infrastructure::stores(services);
    let url = services.config.app_url.clone();
    Arc::new(SetupService::new(stores.setup, stores.marks, crate::auth::accounts(services), url))
}

pub struct SetupModule;

#[async_trait::async_trait]
impl Module for SetupModule {
    fn name(&self) -> &'static str {
        "setup"
    }

    #[cfg(feature = "sql")]
    fn migrations(&self) -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
        infrastructure::migrations()
    }

    fn register(&self, app: App, services: &Services) -> App {
        let service = service(services);
        let announced = service.clone();
        app.state(Setup { service }).middleware(presentation::gate).on_start(move |app| async move {
            announced.set_machines(app.state::<Machines>().service.clone());
            if let Some(link) = announced.link().await? {
                voltrs::log::info(&format!("this Demand has no account yet; open this link to set it up: {link}"));
            }
            Ok(())
        })
    }
}
