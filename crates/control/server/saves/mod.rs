//! Saves: the Saves tab of a server. Several worlds of one server lie side by side on its machine and change places
//! in seconds; see `docs/domains/saves.md`.

pub mod application;
pub mod domain;
mod presentation;

use std::sync::Arc;

use voltrs::App;

use crate::app::{Module, Services};
use application::SaveService;

/// The saves services, registered as one piece of state: `ctx.state::<Saves>()`.
pub struct Saves {
    pub service: Arc<SaveService>,
}

pub struct SavesModule;

#[async_trait::async_trait]
impl Module for SavesModule {
    fn name(&self) -> &'static str {
        "saves"
    }

    fn register(&self, app: App, _services: &Services) -> App {
        let service = Arc::new(SaveService::default());
        let started = service.clone();
        app.state(Saves { service }).on_start(move |app| {
            started.attach(app);
            async { Ok(()) }
        })
    }
}
