//! The tools: every action the panel registers with volt, plus `list_pages` and `read_page` for the data
//! behind each page. Actions run in-process with the caller's request, so their own guards decide access.

use async_trait::async_trait;
use bytes::Bytes;
use serde_json::{Value, json};
use voltrs::__private::{ActionDef, LoaderDef, Payload, TypeScript, inventory};
use voltrs::prelude::*;

use super::Mcp;
use super::protocol::{Outcome, Tools};
use super::reads::{reads, viewable};
use crate::connections::domain::Scope;

/// Actions that only make sense in a browser (signing in or out, registering, recovering a password) and
/// those that need a browser session. An agent already acts for a signed-in account, so these are not offered.
pub const BROWSER_ONLY: [&str; 18] = [
    "sign_in",
    "sign_up",
    "sign_out",
    "forgot_password",
    "reset_password",
    "register_with_invite",
    "verify_email",
    "resend_verification",
    // Guarded by `browser_session`: a token gets 403 from them, so agents are not offered them.
    "change_password",
    "unlink_account",
    "revoke_session",
    "revoke_other_sessions",
    "delete_account",
    "create_api_token",
    "revoke_api_token",
    "approve_app",
    "decline_app",
    "disconnect_app",
];

/// The answer to an app that was let in to view and tries to change something.
const VIEW_ONLY: &str = "This connection may only view. To change things, the person has to disconnect the app in \
    Demand's settings and connect it again with full control.";

const LIST_PAGES: &str = "list_pages";
const READ_PAGE: &str = "read_page";
/// Headers that carry the caller's identity to the page read.
const IDENTITY: [&str; 2] = ["authorization", "cookie"];

/// The actions offered as tools to a connection with this access.
fn actions(scope: Scope) -> impl Iterator<Item = &'static ActionDef> {
    inventory::iter::<ActionDef>
        .into_iter()
        .filter(|action| !BROWSER_ONLY.contains(&action.name))
        .filter(move |action| scope == Scope::Manage || viewable(action.name))
}

/// Every page route that has data, such as `/servers/[id]`, sorted.
pub fn pages() -> Vec<&'static str> {
    let mut routes: Vec<_> = inventory::iter::<LoaderDef>.into_iter().map(|loader| loader.route).collect();
    routes.sort_unstable();
    routes.dedup();
    routes
}

/// Tool descriptions, built from the registry alone.
pub fn list(scope: Scope) -> Vec<Value> {
    let mut tools: Vec<Value> = actions(scope).map(describe).collect();
    tools.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
    tools.push(json!({
        "name": LIST_PAGES,
        "description": "Lists the panel's page routes that have data, such as `/servers/[id]`. Fill in the \
            brackets and pass the path to `read_page`.",
        "inputSchema": { "type": "object", "properties": {} },
        "annotations": { "readOnlyHint": true },
    }));
    tools.push(json!({
        "name": READ_PAGE,
        "description": "Returns the data the panel shows on a page, such as `/servers` for the server list or \
            `/servers/<id>` for one server, with the caller's rights. Add a query when the page takes one.",
        "inputSchema": {
            "type": "object",
            "properties": { "path": { "type": "string", "description": "A page path starting with `/`." } },
            "required": ["path"],
        },
        "annotations": { "readOnlyHint": true },
    }));
    tools
}

/// An action as a tool: its input and output as TypeScript, with the declarations they use.
fn describe(action: &ActionDef) -> Value {
    let mut ts = TypeScript::new();
    let input = action.input.map_or_else(|| "nothing".to_owned(), |describe| describe(&mut ts));
    let output = (action.output)(&mut ts);
    let mut description = format!("Panel action `{}`. Input: {input}. Output: {output}.", action.name);
    let declarations: Vec<&str> = ts.declarations().collect();
    if !declarations.is_empty() {
        description.push_str("\n\n");
        description.push_str(&declarations.join("\n\n"));
    }
    json!({
        "name": action.name,
        "description": description,
        "inputSchema": { "type": "object", "additionalProperties": true },
        "annotations": { "readOnlyHint": reads(action.name) },
    })
}

/// The tools of one request, run as its caller.
pub struct Catalogue<'a> {
    pub ctx: &'a Ctx,
    /// What the connection may do; its account's own rights apply on top.
    pub scope: Scope,
}

#[async_trait]
impl Tools for Catalogue<'_> {
    fn list(&self) -> Vec<Value> {
        list(self.scope)
    }

    async fn call(&self, name: &str, arguments: Value) -> Option<Outcome> {
        if name == LIST_PAGES {
            return Some(Outcome::Done(json!({ "pages": pages() })));
        }
        if name == READ_PAGE {
            return Some(self.read_page(&arguments).await);
        }
        let Some(action) = actions(self.scope).find(|action| action.name == name) else {
            let hidden = actions(Scope::Manage).any(|action| action.name == name);
            return hidden.then(|| Outcome::Failed(VIEW_ONLY.into(), None));
        };
        let body = match arguments {
            Value::Null => Bytes::new(),
            arguments => Bytes::from(serde_json::to_vec(&arguments).unwrap_or_default()),
        };
        Some(match (action.handler)(self.ctx.clone(), Payload::Json(body)).await {
            Ok(value) => Outcome::Done(value),
            Err(error) => failed(&error),
        })
    }
}

impl Catalogue<'_> {
    /// Reads a page's data from the panel's own listener, as the browser does on navigation.
    async fn read_page(&self, arguments: &Value) -> Outcome {
        let Some(path) = arguments.get("path").and_then(Value::as_str).filter(|path| path.starts_with('/')) else {
            return Outcome::Failed("`path` must start with `/`.".into(), None);
        };
        let config = &self.ctx.config().server;
        let host = match config.host.as_str() {
            "" | "0.0.0.0" | "::" | "[::]" => "127.0.0.1".to_owned(),
            // A bare IPv6 address needs brackets inside a URL.
            host if host.contains(':') && !host.starts_with('[') => format!("[{host}]"),
            host => host.to_owned(),
        };
        let base = self.ctx.config().base_path();
        let url = format!("http://{host}:{}{base}/_volt/data", config.port);
        let mut request = self.ctx.state::<Mcp>().http.get(url).query(&[("path", path)]);
        for name in IDENTITY {
            if let Some(value) = self.ctx.header(name) {
                request = request.header(name, value);
            }
        }
        let response = match request.send().await {
            Ok(response) => response,
            Err(error) => return Outcome::Failed(format!("The page could not be read: {error}"), None),
        };
        let status = response.status();
        let body: Value = match response.json().await {
            Ok(body) => body,
            Err(error) => return Outcome::Failed(format!("The page answered {status} without JSON: {error}"), None),
        };
        if status.is_success() {
            Outcome::Done(body)
        } else {
            Outcome::Failed(format!("The page answered {status}."), Some(body))
        }
    }
}

/// An action's error as a tool failure. A redirect is how some actions end successfully, so it is a result.
fn failed(error: &Error) -> Outcome {
    let details = error.to_json(false);
    if let Some(location) = details.get("redirect") {
        return Outcome::Done(json!({ "redirect": location }));
    }
    let message = details.get("message").and_then(Value::as_str).unwrap_or("The action failed.").to_owned();
    Outcome::Failed(message, details.get("fieldErrors").cloned())
}
