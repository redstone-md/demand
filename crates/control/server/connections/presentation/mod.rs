//! HTTP side of connected apps: discovery, registration, tokens, and the page where the person decides.

mod consent;
mod discovery;
mod endpoints;

pub use discovery::challenge;
