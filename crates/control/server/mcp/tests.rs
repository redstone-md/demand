use async_trait::async_trait;
use serde_json::{Value, json};

use super::catalogue::{BROWSER_ONLY, list};
use super::protocol::{Outcome, Tools, answer};
use super::reads;
use crate::connections::domain::Scope;

/// The real tool list; calls are not needed here.
struct Listed(Scope);

#[async_trait]
impl Tools for Listed {
    fn list(&self) -> Vec<Value> {
        list(self.0)
    }

    async fn call(&self, _name: &str, _arguments: Value) -> Option<Outcome> {
        None
    }
}

async fn ask(message: Value) -> Value {
    ask_as(Scope::Manage, message).await
}

async fn ask_as(scope: Scope, message: Value) -> Value {
    answer(&serde_json::to_vec(&message).unwrap(), &Listed(scope)).await.expect("an answer")
}

#[tokio::test]
async fn panel_actions_and_page_reading_are_tools_but_sign_in_is_not() {
    let reply = ask(json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" })).await;
    let names: Vec<&str> =
        reply["result"]["tools"].as_array().unwrap().iter().filter_map(|t| t["name"].as_str()).collect();
    for name in ["power_server", "create_server", "list_saves", "switch_save", "list_pages", "read_page"] {
        assert!(names.contains(&name), "{name} is missing");
    }
    assert!(BROWSER_ONLY.iter().all(|name| !names.contains(name)));
}

#[tokio::test]
async fn a_view_only_connection_is_offered_nothing_that_changes_a_server() {
    let names = async |scope| {
        let reply = ask_as(scope, json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" })).await;
        let tools = reply["result"]["tools"].as_array().unwrap().clone();
        tools.iter().map(|tool| tool["name"].as_str().unwrap().to_owned()).collect::<Vec<_>>()
    };
    let (view, all) = (names(Scope::View).await, names(Scope::Manage).await);
    for name in ["read_console", "read_usage", "list_pages", "read_page"] {
        assert!(view.contains(&name.to_owned()), "{name} is missing");
    }
    for name in ["power_server", "delete_server", "send_console", "save_file", "read_file", "server_backup_password"] {
        assert!(!view.contains(&name.to_owned()) && all.contains(&name.to_owned()), "{name}");
    }
    assert!(reads::all().all(|name| all.contains(&name.to_owned())), "a listed tool was renamed or removed");
}

#[tokio::test]
async fn initialize_keeps_a_known_version_and_offers_the_newest_otherwise() {
    let initialize = |version: &str| json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": { "protocolVersion": version } });
    assert_eq!(ask(initialize("2025-03-26")).await["result"]["protocolVersion"], "2025-03-26");
    assert_eq!(ask(initialize("1999-01-01")).await["result"]["protocolVersion"], "2025-06-18");
}

#[tokio::test]
async fn unknown_methods_are_refused_and_notifications_get_no_answer() {
    let reply = ask(json!({ "jsonrpc": "2.0", "id": 7, "method": "resources/list" })).await;
    assert_eq!((reply["id"].clone(), reply["error"]["code"].clone()), (json!(7), json!(-32601)));
    let note = json!({ "jsonrpc": "2.0", "method": "notifications/initialized" });
    assert!(answer(&serde_json::to_vec(&note).unwrap(), &Listed(Scope::Manage)).await.is_none());
}
