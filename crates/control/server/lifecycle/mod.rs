//! Lifecycle: moves servers between states on their own. For now it stops servers nobody plays on; see
//! `docs/domains/lifecycle.md` for what is planned.

pub mod application;
pub mod domain;
mod infrastructure;

use std::sync::Arc;

use voltrs::App;

use crate::app::{Module, Services};
use application::IdleService;

/// The lifecycle services, registered as one piece of state: `ctx.state::<Lifecycle>()`.
pub struct Lifecycle {
    pub idle: Arc<IdleService>,
}

pub struct LifecycleModule;

#[async_trait::async_trait]
impl Module for LifecycleModule {
    fn name(&self) -> &'static str {
        "lifecycle"
    }

    fn register(&self, app: App, _services: &Services) -> App {
        app.state(Lifecycle { idle: Arc::new(IdleService::default()) }).task(infrastructure::run)
    }
}
