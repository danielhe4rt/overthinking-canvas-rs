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
            Some(_) => Err(ToolFailure::refuse(format!("{key} must be text"))),
        }
    }

    pub fn required_string(&self, key: &str) -> Result<String, ToolFailure> {
        self.string(key)?
            .ok_or_else(|| ToolFailure::refuse(format!("missing field {key}")))
    }

    pub fn integer(&self, key: &str) -> Result<Option<i64>, ToolFailure> {
        match self.get(key) {
            None => Ok(None),
            Some(value) => value
                .as_i64()
                .or_else(|| value.as_str()?.trim().parse().ok())
                .map(Some)
                .ok_or_else(|| ToolFailure::refuse(format!("{key} must be an integer"))),
        }
    }

    pub fn required_integer(&self, key: &str) -> Result<i64, ToolFailure> {
        self.integer(key)?
            .ok_or_else(|| ToolFailure::refuse(format!("missing field {key}")))
    }

    pub fn boolean(&self, key: &str) -> Result<Option<bool>, ToolFailure> {
        match self.get(key) {
            None => Ok(None),
            Some(Value::Bool(flag)) => Ok(Some(*flag)),
            Some(_) => Err(ToolFailure::refuse(format!("{key} must be true or false"))),
        }
    }

    pub fn strings(&self, key: &str) -> Result<Option<Vec<String>>, ToolFailure> {
        let refused = || ToolFailure::refuse(format!("{key} must be a list of texts"));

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
        return Some(content(&json!({ "error": "arguments must be an object" }), true));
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
            content(&json!({ "error": format!("internal error: {error}") }), true)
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
        "path": { "type": "string", "description": "Absolute path of the canvas.json. Its folder is the base for sources.transcript.file." },
        "document": { "type": "object", "description": "The document inline, instead of path." },
        "base_dir": { "type": "string", "description": "Absolute folder to resolve sources.transcript.file when the document comes inline." },
    });
    let mut publish_input = document_input.clone();
    publish_input["note"] = json!({ "type": "string", "description": "What changed in this version." });
    let version = json!({ "type": "integer", "minimum": 1, "description": "Version number. Default: the latest." });

    json!([
        tool(
            "canvas_catalog",
            "Catalog of the canvas blocks (when to use each one and its fields, * on the required ones), the shape of the document root and the shared definitions. With blocks, returns the full definition of each block, with examples.",
            json!({ "blocks": { "type": "array", "items": { "type": "string" }, "description": "Block names, such as actions or timeline." } }),
            &[],
        ),
        tool(
            "canvas_validate",
            "Validates a canvas.json without saving anything: schema, references between frames and transcript. Returns ok, errors and warnings.",
            document_input,
            &[],
        ),
        tool(
            "canvas_publish",
            "Publishes the document as a new version of the canvas <meta.date>-<meta.slug>. Returns slug, version, url, warnings and changes. An invalid document comes back with isError and errors.",
            publish_input,
            &[],
        ),
        tool(
            "canvas_list",
            "Lists the published canvases, newest first.",
            json!({
                "query": { "type": "string", "description": "Text to search in the title, summary, tags and project." },
                "kind": { "type": "string" },
                "project": { "type": "string" },
            }),
            &[],
        ),
        tool(
            "canvas_get",
            "Reads the document of a version and the list of versions. With write_to, writes canvas.json (and sources/transcript.json, if there is one) to a folder to edit and publish again.",
            json!({
                "slug": { "type": "string" },
                "version": version,
                "write_to": { "type": "string", "description": "Absolute folder, or absolute path of a .json file." },
            }),
            &["slug"],
        ),
        tool(
            "canvas_questions",
            "Questions Daniel pinned to items of the canvases, with the item, the frame, the replies and the URL.",
            json!({
                "slug": { "type": "string", "description": "Only the questions of this canvas." },
                "status": { "type": "string", "enum": ["open", "answered", "resolved", "all"], "description": "Default: open." },
            }),
            &[],
        ),
        tool(
            "canvas_answer",
            "Answers a question as the agent. The question becomes answered.",
            json!({
                "question_id": { "type": "integer" },
                "body": { "type": "string" },
                "version": { "type": "integer", "minimum": 1, "description": "Version of the canvas the answer refers to, such as the one you just published." },
            }),
            &["question_id", "body"],
        ),
        tool(
            "canvas_check",
            "Opens the version in headless Chromium and measures the layout: overview zoom, aspect ratio, overlapping frames, overflowing content, clipped link labels and JS errors. Takes screenshots (overview, thumb, mobile and, with frames, one per frame) and returns their absolute paths.",
            json!({
                "slug": { "type": "string" },
                "version": version,
                "frames": { "type": "boolean", "description": "One screenshot per frame. Default: false." },
            }),
            &["slug"],
        ),
        tool(
            "canvas_export",
            "Generates the self-contained HTML of a version (engine embedded, no questions). With destination local (default), writes it to disk and returns path and bytes. With destination waifuvault, uploads it to Daniel's bucket and returns url, reused and bytes; the same HTML of the same version comes back with reused true, without a new upload. The URL is public to anyone with the link.",
            json!({
                "slug": { "type": "string" },
                "version": version,
                "destination": { "type": "string", "enum": ["local", "waifuvault"], "description": "Default: local." },
                "write_to": { "type": "string", "description": "Only with destination local. Absolute folder or .html file. Default: storage/app/exports/." },
            }),
            &["slug"],
        ),
        tool(
            "canvas_upload_image",
            "Uploads a local image (png, jpeg, gif or webp, up to 20 MB) to WaifuVault and returns url, width, height, sha256 and reused. It does not change any canvas: put { src: url, width, height, caption, points_to } in an imageboard item and publish. The same image again comes back with reused true, without a new upload. The URL is public to anyone with the link.",
            json!({ "path": { "type": "string", "description": "Absolute path of the image." } }),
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
