//! The MCP endpoint: AI agents manage Demand through `POST /mcp` with the same rights as the account whose
//! session, API token or connected app signs the request. Every action of the panel is a tool, and `read_page` returns the
//! data of any page, so agents reach everything the web UI does without a second copy of its rules.
//! See `docs/api.md`.
//!
//! The protocol is the Streamable HTTP transport with plain JSON answers and no session. Its messages are
//! small serde structs here rather than `rmcp`'s model: those types track the newest protocol revision and
//! rely on `rmcp`'s own service loop to drop fields older clients do not know, and volt's router cannot host
//! that loop.

mod catalogue;
mod protocol;
mod reads;
mod routes;
#[cfg(test)]
mod tests;

use std::time::Duration;

use voltrs::App;

use crate::app::{Module, Services};

/// What the endpoint keeps between requests: the client for reading pages from the panel's own listener.
pub struct Mcp {
    pub(crate) http: reqwest::Client,
}

/// How long reading a page through the panel's own listener may take.
const PAGE_TIMEOUT: Duration = Duration::from_secs(30);

pub struct McpModule;

#[async_trait::async_trait]
impl Module for McpModule {
    fn name(&self) -> &'static str {
        "mcp"
    }

    fn register(&self, app: App, _services: &Services) -> App {
        let http = reqwest::Client::builder()
            .timeout(PAGE_TIMEOUT)
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .unwrap_or_default();
        app.state(Mcp { http })
    }
}
