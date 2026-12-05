use std::path::PathBuf;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde::Serialize;
use serde_json::{Map, Value, json};

use super::{Caller, canvases, catalog, images, questions, specs};

/// The key a tool's result may carry with the paths of PNG files to send back as images. It never
/// reaches the agent as text.
pub const ATTACHED_IMAGES: &str = "__attached_images";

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
pub async fn call(name: &str, arguments: Value, caller: &Caller) -> Option<Value> {
    let Value::Object(arguments) = arguments else {
        return Some(content(&json!({ "error": "arguments must be an object" }), true));
    };
    let arguments = Arguments(arguments);

    let result = match name {
        "canvas_catalog" => catalog_tool(&arguments),
        "canvas_validate" => canvases::validate(&arguments, caller).await,
        "canvas_publish" => canvases::publish(&arguments, caller).await,
        "canvas_lab_append" => canvases::append_to_lab(&arguments, caller).await,
        "canvas_list" => canvases::list(&arguments, caller).await,
        "canvas_get" => canvases::get(&arguments, caller).await,
        "canvas_check" => canvases::check(&arguments, caller).await,
        "canvas_export" => canvases::export(&arguments, caller).await,
        "canvas_questions" => questions::index(&arguments, caller).await,
        "canvas_answer" => questions::answer(&arguments, caller).await,
        "canvas_upload_image" => images::upload(&arguments, caller).await,
        "spec_check" => specs::check(&arguments, caller).await,
        "spec_doubts" => specs::doubts(&arguments, caller).await,
        "spec_answer" => specs::answer(&arguments, caller).await,
        "spec_scope" => specs::scope(&arguments, caller).await,
        _ => return None,
    };

    Some(match result {
        Ok(mut value) => {
            let attached = take_attached_images(&mut value);
            let mut result = content(&value, false);
            append_images(&mut result, &attached).await;
            result
        }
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

fn take_attached_images(value: &mut Value) -> Vec<PathBuf> {
    let Some(paths) = value.as_object_mut().and_then(|fields| fields.remove(ATTACHED_IMAGES)) else {
        return Vec::new();
    };

    paths
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(PathBuf::from)
        .collect()
}

async fn append_images(result: &mut Value, paths: &[PathBuf]) {
    let Some(blocks) = result["content"].as_array_mut() else {
        return;
    };

    for path in paths {
        match tokio::fs::read(path).await {
            Ok(bytes) => {
                blocks.push(json!({ "type": "image", "data": STANDARD.encode(bytes), "mimeType": "image/png" }))
            }
            Err(error) => tracing::warn!(path = %path.display(), %error, "screenshot not attached"),
        }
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
/// The tools, as a local agent sees them (file paths) or as a remote one does (everything inline).
pub fn definitions(local_files: bool) -> Value {
    let document_input = match local_files {
        true => json!({
            "path": { "type": "string", "description": "Absolute path of the canvas.json. Its folder is the base for sources.transcript.file." },
            "document": { "type": "object", "description": "The document inline, instead of path." },
            "base_dir": { "type": "string", "description": "Absolute folder to resolve sources.transcript.file when the document comes inline." },
        }),
        false => json!({
            "document": { "type": "object", "description": "The canvas document." },
            "transcript": { "type": "string", "description": "The text of the transcript that sources.transcript points to (Google Meet text, or JSON when format is json). The server cannot read your files." },
        }),
    };
    let get_input = match local_files {
        true => json!({
            "slug": { "type": "string" },
            "version": { "type": "integer", "minimum": 1, "description": "Version number. Default: the latest." },
            "write_to": { "type": "string", "description": "Absolute folder, or absolute path of a .json file." },
        }),
        false => json!({
            "slug": { "type": "string" },
            "version": { "type": "integer", "minimum": 1, "description": "Version number. Default: the latest." },
        }),
    };
    let check_description = match local_files {
        true => {
            "Opens the version in headless Chromium and measures the layout: overview zoom, aspect ratio, overlapping frames, overflowing content, clipped link labels and JS errors. Takes screenshots (overview, thumb, mobile and, with frames, one per frame) and returns their absolute paths."
        }
        false => {
            "Opens the version in headless Chromium and measures the layout: overview zoom, aspect ratio, overlapping frames, overflowing content, clipped link labels and JS errors. Returns the screenshots (overview, mobile and, with frames, one per frame) as images."
        }
    };
    let export_input = match local_files {
        true => json!({
            "slug": { "type": "string" },
            "version": { "type": "integer", "minimum": 1, "description": "Version number. Default: the latest." },
            "destination": { "type": "string", "enum": ["local", "link", "waifuvault"], "description": "Default: local." },
            "write_to": { "type": "string", "description": "Only with destination local. Absolute folder or .html file. Default: storage/app/exports/." },
            "lang": { "type": "string", "description": "Language the export opens in (a key of translations, or meta.lang). Default: the document language. The reader can still switch." },
        }),
        false => json!({
            "slug": { "type": "string" },
            "version": { "type": "integer", "minimum": 1, "description": "Version number. Default: the latest." },
            "destination": { "type": "string", "enum": ["link", "waifuvault"], "description": "Default: link." },
            "lang": { "type": "string", "description": "Language the export opens in (a key of translations, or meta.lang). Default: the document language. The reader can still switch." },
        }),
    };
    let image_input = match local_files {
        true => json!({
            "path": { "type": "string", "description": "Absolute path of the image." },
            "data": { "type": "string", "description": "The image as base64, instead of path." },
            "filename": { "type": "string", "description": "Name of the image, with data." },
        }),
        false => json!({
            "data": { "type": "string", "description": "The image as base64." },
            "filename": { "type": "string", "description": "Name of the image, such as diagram.png." },
        }),
    };
    let mut validate_input = document_input.clone();
    validate_input["missing_translations"] = json!({
        "type": "string",
        "description": "A language code, such as en. The answer adds missing: { pointer: original text } with every text that has no translation in that language yet. Translate the values and put them in translations.<lang>.",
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
            "Validates a canvas.json without saving anything: schema, references between frames and transcript. Returns ok, errors and warnings. With missing_translations, also the texts still to translate.",
            validate_input,
            &[],
        ),
        tool(
            "canvas_publish",
            "Publishes the document as a new version of the canvas <meta.date>-<meta.slug>. Returns slug, version, url, warnings and changes. An invalid document comes back with isError and errors.",
            publish_input,
            &[],
        ),
        tool(
            "canvas_lab_append",
            "Adds variants, cases, runs, or cutoffs to an agentlab block of a published canvas and publishes the next version. One call is one entry in the history of the lab. An item with an id that exists (case plus variant for a run) is replaced, and its old value stays in the history. It removes nothing.",
            json!({
                "slug": { "type": "string" },
                "lab": { "type": "string", "description": "The id of the agentlab block." },
                "add": { "type": "object", "description": "{ variants?, cases?, runs?, cutoffs? }: lists with the shapes of the agentlab block." },
                "note": { "type": "string", "description": "What was added and why. It is what the history shows." },
                "base_version": { "type": "integer", "minimum": 1, "description": "The version you read. The call is refused when it is not the latest." },
            }),
            &["slug", "lab", "add", "note"],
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
            "Reads the document of a version and the list of versions. With write_to (local agents only), writes canvas.json (and sources/transcript.json, if there is one) to a folder to edit and publish again.",
            get_input,
            &["slug"],
        ),
        tool(
            "canvas_questions",
            "Questions the team pinned to items of the canvases, with the item, the frame, the replies and the URL.",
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
            check_description,
            json!({
                "slug": { "type": "string" },
                "version": version,
                "frames": { "type": "boolean", "description": "One screenshot per frame. Default: false." },
            }),
            &["slug"],
        ),
        tool(
            "canvas_export",
            "Generates the self-contained HTML of a version (engine embedded, no questions). With destination local, writes it to disk and returns path and bytes. With destination link, returns a signed download URL that works for one hour. With destination waifuvault, uploads it to the team's bucket and returns url, reused and bytes; the same HTML of the same version comes back with reused true, without a new upload. The WaifuVault URL is public to anyone with the link.",
            export_input,
            &["slug"],
        ),
        tool(
            "canvas_upload_image",
            "Uploads an image (png, jpeg, gif or webp, up to 20 MB, or 10 MB as base64) to the team's WaifuVault bucket and returns url, width, height, sha256 and reused. It does not change any canvas: put { src: url, width, height, caption, points_to } in an imageboard item and publish. The same image again comes back with reused true, without a new upload. The URL is public to anyone with the link.",
            image_input,
            &[],
        ),
        tool(
            "spec_check",
            "Sends the specs of one repo and the coverage you found in its code, for review on the Specs page. Send every docs/specs/<feature>/spec.md and scenarios.feature and docs/specs/roles.md, with repo-relative paths. A spec that breaks the format refuses the whole check with errors[], each naming the file and the spec id, and nothing is stored. Otherwise returns product, repo, check, specs, scenarios, warnings, url (the review page of this repo) and doubts (the open doubts of the product). The first check creates the product. Each call adds a check; none is overwritten. With dry_run, validates and stores nothing.",
            spec_check_input(),
            &["product", "repo", "commit", "files"],
        ),
        tool(
            "spec_doubts",
            "Lists the scenarios of a product that a member marked Doubt: anchor, spec_title, scenario_title, note (the question), answer and answered_at. Answer each one with spec_answer.",
            json!({ "product": { "type": "string", "description": "The product slug sent to spec_check." } }),
            &["product"],
        ),
        tool(
            "spec_answer",
            "Answers a doubt of the review. Start with the recommendation, then the facts with refs (src/x.rs:40). A new answer replaces the last one. The verdict stays Doubt until a member decides. Refused when the anchor has no doubt.",
            json!({
                "product": { "type": "string", "description": "The product slug." },
                "anchor": { "type": "string", "description": "The scenario anchor, such as CNV-01/S2." },
                "answer": { "type": "string" },
            }),
            &["product", "anchor", "answer"],
        ),
        tool(
            "spec_scope",
            "Reads the frozen scope of a product: freeze (release, created_at and tags[] of anchor and tag such as @v1, @backlog or @discard; null before the first freeze) and repos[] with, per repo, the path of the scenarios.feature of each spec in its latest check. Write each tag on the tag line of its scenario.",
            json!({ "product": { "type": "string", "description": "The product slug." } }),
            &["product"],
        ),
    ])
}

fn spec_check_input() -> Value {
    let snippet = json!({
        "type": "object",
        "description": "The lines around the evidence, when the line alone does not prove it.",
        "properties": {
            "start": { "type": "integer", "minimum": 1, "description": "Line number of the first line." },
            "lines": { "type": "array", "items": { "type": "string" } },
        },
        "required": ["start", "lines"],
    });
    let evidence = json!({
        "type": "object",
        "properties": {
            "path": { "type": "string", "description": "Repo-relative path of the code or the test." },
            "line": { "type": "integer", "minimum": 1 },
            "snippet": snippet,
        },
        "required": ["path"],
    });

    json!({
        "product": { "type": "string", "description": "Slug of the product, such as overthinking-canvas. Use the same slug for every repo of the product, such as a Laravel app and its Rust port." },
        "product_name": { "type": "string", "description": "Name shown for the product. Default: the slug. A later check with a name renames it." },
        "repo": { "type": "string", "description": "Name of the repository, such as its folder name. Each repo keeps its own checks and coverage." },
        "commit": { "type": "string", "description": "The commit you read: git rev-parse --short HEAD." },
        "stack": { "type": "string", "description": "The stack of the repo, such as laravel or rust." },
        "files": {
            "type": "array",
            "description": "Every spec.md and scenarios.feature under docs/specs, and docs/specs/roles.md.",
            "items": {
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "Repo-relative path, such as docs/specs/2026_12_01_181406_publish-canvas-version/spec.md." },
                    "content": { "type": "string", "description": "The whole file." },
                },
                "required": ["path", "content"],
            },
        },
        "coverage": {
            "type": "array",
            "description": "One item per scenario and per rule: what the code does of it.",
            "items": {
                "type": "object",
                "properties": {
                    "anchor": { "type": "string", "description": "<spec id>/S<n> for a scenario or <spec id>/RN-NN for a rule, such as CNV-01/S2." },
                    "status": { "type": "string", "enum": ["implemented", "partial", "missing"] },
                    "evidence": { "type": "array", "items": evidence },
                    "note": { "type": "string", "description": "One sentence: what is missing or different, or \"no test\"." },
                },
                "required": ["anchor", "status"],
            },
        },
        "dry_run": { "type": "boolean", "description": "Validate and count without storing anything. Default: false." },
    })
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
