//! The MCP server the agent talks to: JSON-RPC 2.0 over Streamable HTTP, answered with plain JSON
//! (no SSE) and without sessions, so `tools/call` works without an `initialize` first.

mod canvases;
mod catalog;
mod images;
mod questions;
mod tools;

use serde_json::{Value, json};

pub const SUPPORTED_PROTOCOL_VERSIONS: [&str; 3] = ["2025-06-18", "2025-03-26", "2024-11-05"];

const PARSE_ERROR: i64 = -32700;
const INVALID_REQUEST: i64 = -32600;
const METHOD_NOT_FOUND: i64 = -32601;
const INVALID_PARAMS: i64 = -32602;

const INSTRUCTIONS: &str = "Canvases infinitos do Daniel. Pra criar: canvas_catalog, escrever o canvas.json, \
canvas_validate, canvas_publish e canvas_check com frames: true; leia os screenshots e publique de novo até o \
check sair limpo. Publicar o mesmo meta.date e meta.slug cria uma versão nova. Perguntas presas nos itens: \
canvas_questions e canvas_answer. Imagens: canvas_upload_image devolve url, width e height pro bloco imageboard \
(a URL do WaifuVault é pública pra quem tiver o link). HTML autocontido: canvas_export, no disco (destination local) \
ou no WaifuVault (destination waifuvault).";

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
pub async fn exchange(body: &[u8]) -> Exchange {
    let Ok(message) = serde_json::from_slice::<Value>(body) else {
        return Exchange::Malformed(parse_error());
    };
    let Value::Object(fields) = &message else {
        return Exchange::Malformed(failure(
            &Value::Null,
            INVALID_REQUEST,
            "mande uma mensagem JSON-RPC por vez (batch não é suportado)",
        ));
    };

    let method = fields.get("method").and_then(Value::as_str);
    let (Some(method), Some(id)) = (method, fields.get("id")) else {
        return Exchange::Accepted;
    };
    let params = fields.get("params").cloned().unwrap_or(Value::Null);

    let response = match answer(method, &params).await {
        Ok(result) => json!({ "jsonrpc": "2.0", "id": id, "result": result }),
        Err((code, message)) => failure(id, code, &message),
    };

    Exchange::Reply(response)
}

async fn answer(method: &str, params: &Value) -> Result<Value, (i64, String)> {
    match method {
        "initialize" => Ok(initialize(params)),
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({ "tools": tools::definitions() })),
        "tools/call" => {
            let name = params.get("name").and_then(Value::as_str).unwrap_or_default();
            let arguments = params.get("arguments").cloned().unwrap_or_else(|| json!({}));

            tools::call(name, arguments)
                .await
                .ok_or_else(|| (INVALID_PARAMS, format!("ferramenta desconhecida: \"{name}\"")))
        }
        other => Err((METHOD_NOT_FOUND, format!("método não suportado: {other}"))),
    }
}

/// The JSON-RPC answer to a body that isn't JSON.
pub fn parse_error() -> Value {
    failure(&Value::Null, PARSE_ERROR, "JSON inválido")
}

fn initialize(params: &Value) -> Value {
    let requested = params.get("protocolVersion").and_then(Value::as_str);
    let version = requested
        .filter(|version| SUPPORTED_PROTOCOL_VERSIONS.contains(version))
        .unwrap_or(SUPPORTED_PROTOCOL_VERSIONS[0]);

    json!({
        "protocolVersion": version,
        "capabilities": { "tools": {} },
        "serverInfo": { "name": "overthinking-canvas", "version": env!("CARGO_PKG_VERSION") },
        "instructions": INSTRUCTIONS,
    })
}

fn failure(id: &Value, code: i64, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}
