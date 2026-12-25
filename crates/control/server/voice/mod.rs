//! Voice: the Voice tab of a TeamSpeak 3 server, with its channels, the people in them and its looks. Everything
//! is asked from the running server through ServerQuery; Demand stores nothing. See `docs/domains/voice.md`.

pub mod application;
pub mod domain;
mod presentation;

use voltrs::App;

use crate::app::{Module, Services};
use application::VoiceService;

/// The voice services, registered as one piece of state: `ctx.state::<Voice>()`.
pub struct Voice {
    pub service: VoiceService,
}

pub struct VoiceModule;

#[async_trait::async_trait]
impl Module for VoiceModule {
    fn name(&self) -> &'static str {
        "voice"
    }

    fn register(&self, app: App, services: &Services) -> App {
        app.state(Voice { service: VoiceService::new(&services.config.app_url) })
    }
}
