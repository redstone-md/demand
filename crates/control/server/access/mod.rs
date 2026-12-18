//! Access: owners invite people by link and grant them presets or capabilities on their resources. Every
//! loader and action that reaches another owner's resource asks the request's `Actor`.

pub mod application;
pub mod domain;
mod infrastructure;
pub mod presentation;

use std::sync::Arc;

use voltrs::App;

use crate::app::{Module, Services};
use application::AccessService;
use infrastructure::Stores;

/// Registered as state: `ctx.state::<Access>()`.
pub struct Access {
    pub service: Arc<AccessService>,
}

impl Access {
    pub fn new(services: &Services) -> Self {
        let stores = Stores::new(services);
        let service = AccessService::new(
            stores.grants,
            stores.invites,
            crate::auth::accounts(services),
            services.mailer.clone(),
            services.config.app_url.clone(),
        );
        Self { service: Arc::new(service) }
    }
}

pub struct AccessModule;

#[async_trait::async_trait]
impl Module for AccessModule {
    fn name(&self) -> &'static str {
        "access"
    }

    #[cfg(feature = "sql")]
    fn migrations(&self) -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
        infrastructure::migrations()
    }

    fn register(&self, app: App, services: &Services) -> App {
        app.state(Access::new(services))
    }
}
