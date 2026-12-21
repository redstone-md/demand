//! JSON-RPC 2.0 messages of the Model Context Protocol and their dispatch, apart from HTTP and from how
//! tools run, so the protocol can be tested on its own.

use async_trait::async_trait;
use serde_json::{Value, json};

/// Protocol revisions this server speaks, newest first; the first is offered to clients asking for another.
pub const VERSIONS: [&str; 3] = ["2025-06-18", "2025-03-26", "2024-11-05"];

const PARSE_ERROR: i64 = -32700;
const INVALID_REQUEST: i64 = -32600;
const METHOD_NOT_FOUND: i64 = -32601;
const INVALID_PARAMS: i64 = -32602;

const INSTRUCTIONS: &str = "Demand runs game servers on demand: on the owner's machines or on cloud machines it \
creates, sleeping them when nobody plays and backing them up to the owner's storage. Every tool except \
`list_pages` and `read_page` is an action of the web panel, run with the rights of the account that signed \
this connection; its description gives its input and output as TypeScript. To find ids and current state, \
call `list_pages`, then `read_page` with a concrete path such as `/servers` or `/servers/<id>`.";

/// A tool's outcome: its JSON value, or the message it failed with.
pub enum Outcome {
    Done(Value),
    Failed(String, Option<Value>),
}

/// The tools a connection may call.
#[async_trait]
pub trait Tools: Send + Sync {
    /// Every tool as MCP describes it: name, description and input schema.
    fn list(&self) -> Vec<Value>;
    /// Runs tool `name`; `None` when there is no such tool.
    async fn call(&self, name: &str, arguments: Value) -> Option<Outcome>;
}

/// The answer to one HTTP body: `None` when it held only notifications or responses, which get 202.
pub async fn answer(body: &[u8], tools: &dyn Tools) -> Option<Value> {
    let message: Value = match serde_json::from_slice(body) {
        Ok(message) => message,
        Err(error) => return Some(failure(Value::Null, PARSE_ERROR, &format!("Invalid JSON: {error}"))),
    };
    match message {
        Value::Array(batch) => {
            let mut answers = Vec::new();
            for message in batch {
                if let Some(answer) = one(message, tools).await {
                    answers.push(answer);
                }
            }
            (!answers.is_empty()).then_some(Value::Array(answers))
        }
        message => one(message, tools).await,
    }
}

async fn one(message: Value, tools: &dyn Tools) -> Option<Value> {
    let id = message.get("id").cloned();
    let Some(method) = message.get("method").and_then(Value::as_str) else {
        // A client's response to a server request; this server sends none, so there is nothing to answer.
        return id.is_none().then(|| failure(Value::Null, INVALID_REQUEST, "Expected a request."));
    };
    // Notifications carry no id and get no answer.
    let id = id?;
    let params = message.get("params").cloned().unwrap_or(Value::Null);
    Some(match method {
        "initialize" => success(id, initialize(&params)),
        "ping" => success(id, json!({})),
        "tools/list" => success(id, json!({ "tools": tools.list() })),
        "tools/call" => call(id, &params, tools).await,
        _ => failure(id, METHOD_NOT_FOUND, &format!("Unknown method `{method}`.")),
    })
}

fn initialize(params: &Value) -> Value {
    let asked = params.get("protocolVersion").and_then(Value::as_str);
    let version = asked.filter(|asked| VERSIONS.contains(asked)).unwrap_or(VERSIONS[0]);
    json!({
        "protocolVersion": version,
        "capabilities": { "tools": {} },
        "serverInfo": { "name": "demand", "version": env!("CARGO_PKG_VERSION") },
        "instructions": INSTRUCTIONS,
    })
}

async fn call(id: Value, params: &Value, tools: &dyn Tools) -> Value {
    let Some(name) = params.get("name").and_then(Value::as_str) else {
        return failure(id, INVALID_PARAMS, "`name` is required.");
    };
    let arguments = params.get("arguments").cloned().unwrap_or(Value::Null);
    match tools.call(name, arguments).await {
        None => failure(id, INVALID_PARAMS, &format!("Unknown tool `{name}`.")),
        Some(Outcome::Done(value)) => success(id, result(&value, false)),
        Some(Outcome::Failed(message, details)) => {
            let value = json!({ "error": message, "details": details });
            success(id, result(&value, true))
        }
    }
}

/// A tool result: the value as pretty JSON text, and as structured content when it is an object.
fn result(value: &Value, failed: bool) -> Value {
    let text = serde_json::to_string_pretty(value).unwrap_or_default();
    let mut result = json!({ "content": [{ "type": "text", "text": text }], "isError": failed });
    if value.is_object() {
        result["structuredContent"] = value.clone();
    }
    result
}

fn success(id: Value, result: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": result })
}

fn failure(id: Value, code: i64, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}
