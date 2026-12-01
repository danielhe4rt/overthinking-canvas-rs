use std::path::{Path, PathBuf};

use laravel::foundation;
use laravel::task;
use serde::Serialize;
use serde_json::{Value, json};

use super::tools::{Arguments, ToolFailure, ToolResult, to_value};
use crate::actions::canvases::{self, DocumentError, Draft, ExportError, ExportUploadError};
use crate::http::props::{CanvasSummary, VersionSummary};
use crate::models::{Author, Canvas, CanvasVersion};
use crate::support::canvas::slug;

const TRANSCRIPT_FILE: &str = "sources/transcript.json";

#[derive(Serialize)]
struct ListedCanvas {
    #[serde(flatten)]
    summary: CanvasSummary,
    url: String,
}

pub async fn validate(arguments: &Arguments) -> ToolResult {
    let draft = draft(arguments).await?;
    let validation = canvases::validate(&draft).await;

    let mut warnings = validation.warnings.clone();
    warnings.extend(existing_canvas_warning(&draft.document).await?);

    Ok(json!({
        "ok": validation.is_valid(),
        "slug": slug(&draft.document),
        "errors": validation.errors,
        "warnings": warnings,
    }))
}

pub async fn publish(arguments: &Arguments) -> ToolResult {
    let draft = draft(arguments).await?;
    let note = arguments.string("note")?;
    let existing = existing_canvas_warning(&draft.document).await?;

    let published = match canvases::publish(&draft, note, Author::Agent).await {
        Ok(published) => published,
        Err(DocumentError::Invalid(errors)) => {
            return Err(ToolFailure::Refused(json!({ "ok": false, "errors": errors })));
        }
        Err(DocumentError::Failed(error)) => return Err(error.into()),
    };
    refresh_thumbnail_later(&published.canvas.slug);

    let mut warnings: Vec<String> = existing.into_iter().collect();
    warnings.extend(published.warnings);

    Ok(json!({
        "slug": published.canvas.slug,
        "version": published.version.number,
        "url": canvas_url(&published.canvas.slug),
        "warnings": warnings,
        "changes": published.version.changes,
    }))
}

pub async fn list(arguments: &Arguments) -> ToolResult {
    let query = arguments.string("query")?.map(|query| query.to_lowercase());
    let kind = arguments.string("kind")?;
    let project = arguments.string("project")?;

    let canvases: Vec<ListedCanvas> = CanvasSummary::all()
        .await?
        .into_iter()
        .filter(|canvas| kind.is_none() || canvas.kind == kind)
        .filter(|canvas| project.is_none() || canvas.project == project)
        .filter(|canvas| query.as_deref().is_none_or(|query| mentions(canvas, query)))
        .map(|summary| ListedCanvas {
            url: canvas_url(&summary.slug),
            summary,
        })
        .collect();

    to_value(canvases)
}

pub async fn get(arguments: &Arguments) -> ToolResult {
    let canvas = find_canvas(arguments).await?;
    let version = find_version(&canvas, arguments).await?;
    let versions: Vec<VersionSummary> = canvas
        .versions()
        .order_by(CanvasVersion::number.desc())
        .get()
        .await?
        .iter()
        .map(VersionSummary::from)
        .collect();

    let mut result = json!({
        "slug": canvas.slug,
        "version": version.number,
        "latest_version": canvas.current_version,
        "url": format!("{}?v={}", canvas_url(&canvas.slug), version.number),
        "versions": versions,
    });

    match arguments.string("write_to")? {
        Some(destination) => {
            result["written"] = write_draft(&version, &absolute_path("write_to", &destination)?).await?
        }
        None => result["document"] = version.document.clone(),
    }

    Ok(result)
}

pub async fn check(arguments: &Arguments) -> ToolResult {
    let mut canvas = find_canvas(arguments).await?;
    let version = find_version(&canvas, arguments).await?;
    let frames = arguments.boolean("frames")?.unwrap_or(false);

    to_value(canvases::check(&mut canvas, &version, frames).await?)
}

pub async fn export(arguments: &Arguments) -> ToolResult {
    let to_vault = match arguments.string("destination")?.as_deref() {
        None | Some("local") => false,
        Some("waifuvault") => true,
        Some(other) => {
            return Err(ToolFailure::refuse(format!(
                "destination \"{other}\" does not exist. Use local or waifuvault."
            )));
        }
    };
    let canvas = find_canvas(arguments).await?;
    let version = find_version(&canvas, arguments).await?;

    match to_vault {
        true => export_to_vault(&canvas, &version).await,
        false => export_to_disk(&canvas, &version, arguments).await,
    }
}

async fn export_to_disk(canvas: &Canvas, version: &CanvasVersion, arguments: &Arguments) -> ToolResult {
    let html = match canvases::export(canvas, version).await {
        Ok(html) => html,
        Err(missing @ ExportError::MissingBuild) => return Err(ToolFailure::refuse(missing.to_string())),
        Err(ExportError::Failed(error)) => return Err(error.into()),
    };

    let name = format!("{}-v{}.html", canvas.slug, version.number);
    let file = match arguments.string("write_to")? {
        Some(destination) => {
            let destination = absolute_path("write_to", &destination)?;
            let is_file = destination.extension().is_some_and(|extension| extension == "html");
            if is_file { destination } else { destination.join(name) }
        }
        None => std::path::absolute(laravel::config().app.storage_path(format!("app/exports/{name}")))?,
    };
    write(&file, html.as_bytes()).await?;

    Ok(json!({ "path": file.display().to_string(), "bytes": html.len() }))
}

async fn export_to_vault(canvas: &Canvas, version: &CanvasVersion) -> ToolResult {
    let uploaded = canvases::upload_export(canvas, version)
        .await
        .map_err(|error| match error {
            ExportUploadError::Failed(error) => ToolFailure::Failed(error),
            readable => ToolFailure::refuse(readable.to_string()),
        })?;

    Ok(json!({
        "url": uploaded.export.url,
        "reused": uploaded.reused,
        "bytes": uploaded.export.size,
    }))
}

pub async fn find_canvas(arguments: &Arguments) -> Result<Canvas, ToolFailure> {
    let slug = arguments.required_string("slug")?;

    Canvas::first_where(Canvas::slug.eq(&slug))
        .await?
        .ok_or_else(|| ToolFailure::refuse(format!("the canvas \"{slug}\" does not exist. See canvas_list.")))
}

pub fn canvas_url(slug: &str) -> String {
    format!("{}/c/{slug}", laravel::config().app.url)
}

async fn find_version(canvas: &Canvas, arguments: &Arguments) -> Result<CanvasVersion, ToolFailure> {
    let number = arguments.integer("version")?;

    canvas.find_version(number).await?.ok_or_else(|| {
        ToolFailure::refuse(format!(
            "v{} does not exist in {} (the latest is v{})",
            number.unwrap_or(canvas.current_version),
            canvas.slug,
            canvas.current_version
        ))
    })
}

/// The draft from `path`, or from `document` with an optional `base_dir`.
async fn draft(arguments: &Arguments) -> Result<Draft, ToolFailure> {
    if let Some(path) = arguments.string("path")? {
        let path = absolute_path("path", &path)?;
        let exists = tokio::fs::try_exists(&path).await.unwrap_or(false);
        if !exists {
            return Err(ToolFailure::refuse(format!("file does not exist: {}", path.display())));
        }

        return Draft::from_file(&path).await.map_err(|error| match error {
            DocumentError::Invalid(errors) => ToolFailure::Refused(json!({ "ok": false, "errors": errors })),
            DocumentError::Failed(error) => error.into(),
        });
    }

    let document = match arguments.get("document") {
        Some(Value::String(text)) => serde_json::from_str(text)
            .map_err(|error| ToolFailure::refuse(format!("document: invalid JSON: {error}")))?,
        Some(document) => document.clone(),
        None => {
            return Err(ToolFailure::refuse(
                "send path (absolute path of the canvas.json) or document",
            ));
        }
    };

    let draft = Draft::new(document);
    match arguments.string("base_dir")? {
        Some(base_dir) => Ok(draft.with_base_dir(absolute_path("base_dir", &base_dir)?)),
        None => Ok(draft),
    }
}

async fn existing_canvas_warning(document: &Value) -> Result<Option<String>, ToolFailure> {
    let Some(slug) = slug(document) else {
        return Ok(None);
    };
    let Some(canvas) = Canvas::first_where(Canvas::slug.eq(&slug)).await? else {
        return Ok(None);
    };

    Ok(Some(format!(
        "the canvas {slug} already exists (v{}, \"{}\"); publishing creates v{}",
        canvas.current_version,
        canvas.title,
        canvas.current_version + 1
    )))
}

/// Writes the version as a draft the agent can edit and publish again: `canvas.json`, plus the
/// stored transcript (already redacted) as `sources/transcript.json`.
async fn write_draft(version: &CanvasVersion, destination: &Path) -> Result<Value, ToolFailure> {
    let is_file = destination.extension().is_some_and(|extension| extension == "json");
    let (folder, canvas_file) = match is_file {
        true => (
            destination.parent().unwrap_or(destination).to_path_buf(),
            destination.to_path_buf(),
        ),
        false => (destination.to_path_buf(), destination.join("canvas.json")),
    };

    let mut document = version.document.clone();
    let mut written = json!({ "canvas": canvas_file.display().to_string() });

    if let Some(transcript) = &version.transcript {
        let transcript_file = folder.join(TRANSCRIPT_FILE);
        write(&transcript_file, serde_json::to_string_pretty(transcript)?.as_bytes()).await?;
        point_at_stored_transcript(&mut document);
        written["transcript"] = json!(transcript_file.display().to_string());
    }

    write(&canvas_file, serde_json::to_string_pretty(&document)?.as_bytes()).await?;

    Ok(written)
}

fn point_at_stored_transcript(document: &mut Value) {
    let Some(source) = document
        .pointer_mut("/sources/transcript")
        .and_then(Value::as_object_mut)
    else {
        return;
    };

    source.remove("redact");
    source.insert("file".to_owned(), json!(TRANSCRIPT_FILE));
    source.insert("format".to_owned(), json!("json"));
}

fn refresh_thumbnail_later(slug: &str) {
    let is_server = foundation::host().is_some_and(|host| host.is_server());
    if !is_server {
        return;
    }

    let slug = slug.to_owned();
    let scheduled = task::background(async move {
        if let Err(error) = canvases::refresh_thumbnail(&slug).await {
            tracing::warn!(%slug, %error, "thumbnail not refreshed");
        }

        Ok(())
    });
    if let Err(error) = scheduled {
        tracing::warn!(%error, "thumbnail not scheduled");
    }
}

fn mentions(canvas: &CanvasSummary, query: &str) -> bool {
    let fields = [Some(&canvas.title), Some(&canvas.summary), canvas.project.as_ref()];

    fields
        .into_iter()
        .flatten()
        .chain(&canvas.tags)
        .any(|text| text.to_lowercase().contains(query))
}

pub(super) fn absolute_path(field: &str, path: &str) -> Result<PathBuf, ToolFailure> {
    let path = PathBuf::from(path);
    if !path.is_absolute() {
        return Err(ToolFailure::refuse(format!(
            "{field} must be an absolute path: {}",
            path.display()
        )));
    }

    Ok(path)
}

async fn write(file: &Path, contents: &[u8]) -> Result<(), ToolFailure> {
    if let Some(folder) = file.parent() {
        tokio::fs::create_dir_all(folder).await?;
    }
    tokio::fs::write(file, contents).await?;

    Ok(())
}
