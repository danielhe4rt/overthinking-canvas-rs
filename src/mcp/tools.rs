use serde::Serialize;
use serde_json::{Map, Value, json};

use super::{canvases, catalog, images, questions};

/// Why a tool call came back with `isError`: the agent sent something the tool refuses, with the
/// reason as JSON, or something failed inside the server.
#[derive(Debug)]
pub enum ToolFailure {
    Refused(Value),
    Failed(laravel::Error),
}

impl ToolFailure {
    pub fn refuse(message: impl Into<String>) -> Self {
        Self::Refused(json!({ "error": message.into() }))
    }
}

impl From<laravel::Error> for ToolFailure {
    fn from(error: laravel::Error) -> Self {
        Self::Failed(error)
    }
}

impl From<std::io::Error> for ToolFailure {
    fn from(error: std::io::Error) -> Self {
        Self::Failed(error.into())
    }
}

impl From<serde_json::Error> for ToolFailure {
    fn from(error: serde_json::Error) -> Self {
        Self::Failed(error.into())
    }
}

pub type ToolResult = Result<Value, ToolFailure>;

/// A tool's `arguments`, read field by field with readable errors for the agent.
pub struct Arguments(Map<String, Value>);

impl Arguments {
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.0.get(key).filter(|value| !value.is_null())
    }

    pub fn string(&self, key: &str) -> Result<Option<String>, ToolFailure> {
        match self.get(key) {
            None => Ok(None),
            Some(Value::String(text)) if text.trim().is_empty() => Ok(None),
            Some(Value::String(text)) => Ok(Some(text.trim().to_owned())),
            Some(_) => Err(ToolFailure::refuse(format!("{key} precisa ser texto"))),
        }
    }

    pub fn required_string(&self, key: &str) -> Result<String, ToolFailure> {
        self.string(key)?
            .ok_or_else(|| ToolFailure::refuse(format!("falta o campo {key}")))
    }

    pub fn integer(&self, key: &str) -> Result<Option<i64>, ToolFailure> {
        match self.get(key) {
            None => Ok(None),
            Some(value) => value
                .as_i64()
                .or_else(|| value.as_str()?.trim().parse().ok())
                .map(Some)
                .ok_or_else(|| ToolFailure::refuse(format!("{key} precisa ser um número inteiro"))),
        }
    }

    pub fn required_integer(&self, key: &str) -> Result<i64, ToolFailure> {
        self.integer(key)?
            .ok_or_else(|| ToolFailure::refuse(format!("falta o campo {key}")))
    }

    pub fn boolean(&self, key: &str) -> Result<Option<bool>, ToolFailure> {
        match self.get(key) {
            None => Ok(None),
            Some(Value::Bool(flag)) => Ok(Some(*flag)),
            Some(_) => Err(ToolFailure::refuse(format!("{key} precisa ser true ou false"))),
        }
    }

    pub fn strings(&self, key: &str) -> Result<Option<Vec<String>>, ToolFailure> {
        let refused = || ToolFailure::refuse(format!("{key} precisa ser uma lista de textos"));

        match self.get(key) {
            None => Ok(None),
            Some(Value::String(text)) => Ok(Some(vec![text.clone()])),
            Some(Value::Array(items)) => items
                .iter()
                .map(|item| item.as_str().map(str::to_owned).ok_or_else(refused))
                .collect::<Result<_, _>>()
                .map(Some),
            Some(_) => Err(refused()),
        }
    }
}

/// Runs a tool and wraps its outcome as MCP content. `None` when no tool has that name.
pub async fn call(name: &str, arguments: Value) -> Option<Value> {
    let Value::Object(arguments) = arguments else {
        return Some(content(&json!({ "error": "arguments precisa ser um objeto" }), true));
    };
    let arguments = Arguments(arguments);

    let result = match name {
        "canvas_catalog" => catalog_tool(&arguments),
        "canvas_validate" => canvases::validate(&arguments).await,
        "canvas_publish" => canvases::publish(&arguments).await,
        "canvas_list" => canvases::list(&arguments).await,
        "canvas_get" => canvases::get(&arguments).await,
        "canvas_check" => canvases::check(&arguments).await,
        "canvas_export" => canvases::export(&arguments).await,
        "canvas_questions" => questions::index(&arguments).await,
        "canvas_answer" => questions::answer(&arguments).await,
        "canvas_upload_image" => images::upload(&arguments).await,
        _ => return None,
    };

    Some(match result {
        Ok(value) => content(&value, false),
        Err(ToolFailure::Refused(reason)) => content(&reason, true),
        Err(ToolFailure::Failed(error)) => {
            tracing::error!(tool = name, %error, "MCP tool failed");
            content(&json!({ "error": format!("erro interno: {error}") }), true)
        }
    })
}

pub fn to_value(value: impl Serialize) -> ToolResult {
    Ok(serde_json::to_value(value)?)
}

fn catalog_tool(arguments: &Arguments) -> ToolResult {
    match arguments.strings("blocks")? {
        Some(names) if !names.is_empty() => catalog::definitions(&names).map_err(ToolFailure::refuse),
        _ => Ok(catalog::compact()),
    }
}

fn content(value: &Value, is_error: bool) -> Value {
    let text = serde_json::to_string_pretty(value).unwrap_or_default();
    let mut result = json!({ "content": [{ "type": "text", "text": text }] });
    if is_error {
        result["isError"] = json!(true);
    }

    result
}

/// The tools and their input schemas, as `tools/list` returns them.
pub fn definitions() -> Value {
    let document_input = json!({
        "path": { "type": "string", "description": "Caminho absoluto do canvas.json. A pasta dele é a base de sources.transcript.file." },
        "document": { "type": "object", "description": "O documento inline, no lugar de path." },
        "base_dir": { "type": "string", "description": "Pasta absoluta pra resolver sources.transcript.file quando o documento vem inline." },
    });
    let mut publish_input = document_input.clone();
    publish_input["note"] = json!({ "type": "string", "description": "O que mudou nesta versão." });
    let version = json!({ "type": "integer", "minimum": 1, "description": "Número da versão. Padrão: a última." });

    json!([
        tool(
            "canvas_catalog",
            "Catálogo dos blocos do canvas (quando usar cada um e os campos, * nos obrigatórios), a forma da raiz do documento e as definições comuns. Com blocks, devolve a definição completa de cada bloco, com exemplos.",
            json!({ "blocks": { "type": "array", "items": { "type": "string" }, "description": "Nomes dos blocos, como actions ou timeline." } }),
            &[],
        ),
        tool(
            "canvas_validate",
            "Valida um canvas.json sem gravar nada: schema, referências entre quadros e transcript. Devolve ok, errors e warnings.",
            document_input,
            &[],
        ),
        tool(
            "canvas_publish",
            "Publica o documento como uma versão nova do canvas <meta.date>-<meta.slug>. Devolve slug, version, url, warnings e changes. Documento inválido volta com isError e errors.",
            publish_input,
            &[],
        ),
        tool(
            "canvas_list",
            "Lista os canvases publicados, do mais novo pro mais velho.",
            json!({
                "query": { "type": "string", "description": "Texto pra buscar no título, resumo, tags e projeto." },
                "kind": { "type": "string" },
                "project": { "type": "string" },
            }),
            &[],
        ),
        tool(
            "canvas_get",
            "Lê o documento de uma versão e a lista de versões. Com write_to, grava canvas.json (e sources/transcript.json, se houver) numa pasta pra editar e publicar de novo.",
            json!({
                "slug": { "type": "string" },
                "version": version,
                "write_to": { "type": "string", "description": "Pasta absoluta, ou caminho absoluto de um arquivo .json." },
            }),
            &["slug"],
        ),
        tool(
            "canvas_questions",
            "Perguntas que o Daniel prendeu nos itens dos canvases, com o item, o quadro, as respostas e a URL.",
            json!({
                "slug": { "type": "string", "description": "Só as perguntas deste canvas." },
                "status": { "type": "string", "enum": ["open", "answered", "resolved", "all"], "description": "Padrão: open." },
            }),
            &[],
        ),
        tool(
            "canvas_answer",
            "Responde uma pergunta como agente. A pergunta fica answered.",
            json!({
                "question_id": { "type": "integer" },
                "body": { "type": "string" },
                "version": { "type": "integer", "minimum": 1, "description": "Versão do canvas de que a resposta fala, como a que você acabou de publicar." },
            }),
            &["question_id", "body"],
        ),
        tool(
            "canvas_check",
            "Abre a versão no Chromium headless e mede o layout: zoom da visão geral, proporção, quadros sobrepostos, conteúdo vazando, rótulos de link cortados e erros de JS. Gera screenshots (overview, thumb, mobile e, com frames, um por quadro) e devolve os caminhos absolutos.",
            json!({
                "slug": { "type": "string" },
                "version": version,
                "frames": { "type": "boolean", "description": "Um screenshot por quadro. Padrão: false." },
            }),
            &["slug"],
        ),
        tool(
            "canvas_export",
            "Gera o HTML autocontido de uma versão (motor embutido, sem perguntas). Com destination local (padrão), grava no disco e devolve path e bytes. Com destination waifuvault, sobe pro bucket do Daniel e devolve url, reused e bytes; o mesmo HTML da mesma versão volta com reused true, sem subir outra vez. A URL é pública pra quem tiver o link.",
            json!({
                "slug": { "type": "string" },
                "version": version,
                "destination": { "type": "string", "enum": ["local", "waifuvault"], "description": "Padrão: local." },
                "write_to": { "type": "string", "description": "Só com destination local. Pasta absoluta ou arquivo .html. Padrão: storage/app/exports/." },
            }),
            &["slug"],
        ),
        tool(
            "canvas_upload_image",
            "Sobe uma imagem local (png, jpeg, gif ou webp, até 20 MB) pro WaifuVault e devolve url, width, height, sha256 e reused. Não mexe em canvas nenhum: ponha { src: url, width, height, caption, points_to } num item de imageboard e publique. A mesma imagem de novo volta com reused true, sem subir outra vez. A URL é pública pra quem tiver o link.",
            json!({ "path": { "type": "string", "description": "Caminho absoluto da imagem." } }),
            &["path"],
        ),
    ])
}

fn tool(name: &str, description: &str, properties: Value, required: &[&str]) -> Value {
    json!({
        "name": name,
        "description": description,
        "inputSchema": {
            "type": "object",
            "properties": properties,
            "required": required,
            "additionalProperties": false,
        },
    })
}
