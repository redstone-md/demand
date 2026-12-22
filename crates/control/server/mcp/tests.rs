use async_trait::async_trait;
use serde_json::{Value, json};

use super::catalogue::{BROWSER_ONLY, list};
use super::protocol::{Outcome, Tools, answer};

/// The real tool list; calls are not needed here.
struct Listed;

#[async_trait]
impl Tools for Listed {
    fn list(&self) -> Vec<Value> {
        list()
    }

    async fn call(&self, _name: &str, _arguments: Value) -> Option<Outcome> {
        None
    }
}

async fn ask(message: Value) -> Value {
    answer(&serde_json::to_vec(&message).unwrap(), &Listed).await.expect("an answer")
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
    assert!(answer(&serde_json::to_vec(&note).unwrap(), &Listed).await.is_none());
}
