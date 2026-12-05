//! The MCP server the agent talks to: JSON-RPC 2.0 over Streamable HTTP, answered with plain JSON
//! (no SSE) and without sessions, so `tools/call` works without an `initialize` first.

mod caller;
mod canvases;
mod catalog;
mod images;
mod questions;
mod specs;
mod tools;

use serde_json::{Value, json};

pub use caller::Caller;

pub const SUPPORTED_PROTOCOL_VERSIONS: [&str; 3] = ["2025-06-18", "2025-03-26", "2024-11-05"];

const PARSE_ERROR: i64 = -32700;
const INVALID_REQUEST: i64 = -32600;
const METHOD_NOT_FOUND: i64 = -32601;
const INVALID_PARAMS: i64 = -32602;

const INSTRUCTIONS: &str = "Daniel's infinite canvases. To create one: canvas_catalog, write the canvas.json, \
canvas_validate, canvas_publish and canvas_check with frames: true; read the screenshots and publish again until \
the check comes back clean. Publishing the same meta.date and meta.slug creates a new version. Questions pinned to \
items: canvas_questions and canvas_answer. Images: canvas_upload_image returns url, width and height for the \
imageboard block (the WaifuVault URL is public to anyone with the link). Self-contained HTML: canvas_export, to disk \
(destination local) or to WaifuVault (destination waifuvault). Specs of a repository: spec_check sends the \
spec files and the coverage of one repo, spec_doubts and spec_answer answer the doubts of the review, and spec_scope \
reads the frozen scope to write as tags.";

/// What the HTTP layer sends back for one message.
#[derive(Debug, PartialEq)]
pub enum Exchange {
    /// A notification or a client's response: `202` without a body.
    Accepted,
    /// The JSON-RPC response to a request: `200`.
    Reply(Value),
    /// A body that isn't one JSON-RPC message: `400` with the error.
    Malformed(Value),
}

/// Answers one JSON-RPC message.
pub async fn exchange(body: &[u8], caller: &Caller) -> Exchange {
    let Ok(message) = serde_json::from_slice::<Value>(body) else {
        return Exchange::Malformed(parse_error());
    };
    let Value::Object(fields) = &message else {
        return Exchange::Malformed(failure(
            &Value::Null,
            INVALID_REQUEST,
            "send one JSON-RPC message at a time (batch is not supported)",
        ));
    };

    let method = fields.get("method").and_then(Value::as_str);
    let (Some(method), Some(id)) = (method, fields.get("id")) else {
        return Exchange::Accepted;
    };
    let params = fields.get("params").cloned().unwrap_or(Value::Null);

    let response = match answer(method, &params, caller).await {
        Ok(result) => json!({ "jsonrpc": "2.0", "id": id, "result": result }),
        Err((code, message)) => failure(id, code, &message),
    };

    Exchange::Reply(response)
}

async fn answer(method: &str, params: &Value, caller: &Caller) -> Result<Value, (i64, String)> {
    match method {
        "initialize" => Ok(initialize(params, caller)),
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({ "tools": tools::definitions(caller.local_files) })),
        "tools/call" => {
            let name = params.get("name").and_then(Value::as_str).unwrap_or_default();
            let arguments = params.get("arguments").cloned().unwrap_or_else(|| json!({}));

            tools::call(name, arguments, caller)
                .await
                .ok_or_else(|| (INVALID_PARAMS, format!("unknown tool: \"{name}\"")))
        }
        other => Err((METHOD_NOT_FOUND, format!("method not supported: {other}"))),
    }
}

/// The JSON-RPC answer to a body that isn't JSON.
pub fn parse_error() -> Value {
    failure(&Value::Null, PARSE_ERROR, "invalid JSON")
}

fn initialize(params: &Value, caller: &Caller) -> Value {
    let requested = params.get("protocolVersion").and_then(Value::as_str);
    let version = requested
        .filter(|version| SUPPORTED_PROTOCOL_VERSIONS.contains(version))
        .unwrap_or(SUPPORTED_PROTOCOL_VERSIONS[0]);

    json!({
        "protocolVersion": version,
        "capabilities": { "tools": {} },
        "serverInfo": { "name": "overthinking-canvas", "version": env!("CARGO_PKG_VERSION") },
        "instructions": format!("{INSTRUCTIONS} You work in the team \"{}\".", caller.team.name),
    })
}

fn failure(id: &Value, code: i64, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}
