use std::path::{Path, PathBuf};

use laravel::foundation;
use laravel::prelude::*;
use laravel::task;
use laravel::url;
use serde::Serialize;
use serde_json::{Value, json};

use super::Caller;
use super::tools::{ATTACHED_IMAGES, Arguments, ToolFailure, ToolResult, to_value};
use crate::actions::canvases::{self, DocumentError, Draft, ExportError, ExportUploadError, Published};
use crate::http::handlers::{canvas_exports, canvases as canvas_pages};
use crate::http::props::{CanvasSummary, VersionSummary};
use crate::models::{Author, Canvas, CanvasVersion, Team};
use crate::support::canvas::{self as canvas, slug};

const TRANSCRIPT_FILE: &str = "sources/transcript.json";
const MAX_ATTACHED_FRAMES: usize = 12;

#[derive(Serialize)]
struct ListedCanvas {
    #[serde(flatten)]
    summary: CanvasSummary,
    url: String,
}

pub async fn validate(arguments: &Arguments, caller: &Caller) -> ToolResult {
    let draft = draft(arguments, caller).await?;
    let validation = canvases::validate(&draft).await;

    let mut warnings = validation.warnings.clone();
    warnings.extend(existing_canvas_warning(&caller.team, &draft.document).await?);

    let mut answer = json!({
        "ok": validation.is_valid(),
        "slug": slug(&draft.document),
        "errors": validation.errors,
        "warnings": warnings,
    });
    if let Some(lang) = arguments.string("missing_translations")? {
        answer["missing"] = Value::Object(missing_translations(&draft.document, &lang));
    }

    Ok(answer)
}

/// Each text of the document with no translation in `lang`, by pointer, with its original.
fn missing_translations(document: &Value, lang: &str) -> serde_json::Map<String, Value> {
    let translated = document
        .pointer(&format!("/translations/{lang}"))
        .and_then(Value::as_object);

    canvas::translatable_pointers(document)
        .into_iter()
        .filter(|pointer| !translated.is_some_and(|texts| texts.contains_key(pointer)))
        .filter_map(|pointer| {
            let original = document.pointer(&pointer)?.clone();
            Some((pointer, original))
        })
        .collect()
}

pub async fn publish(arguments: &Arguments, caller: &Caller) -> ToolResult {
    let draft = draft(arguments, caller).await?;
    let note = arguments.string("note")?;
    let existing = existing_canvas_warning(&caller.team, &draft.document).await?;

    let published = canvases::publish(&caller.team, &draft, note, Author::Agent).await;

    published_answer(published, caller, existing.into_iter().collect())
}

pub async fn append_to_lab(arguments: &Arguments, caller: &Caller) -> ToolResult {
    let canvas = find_canvas(arguments, caller).await?;
    let lab = arguments.required_string("lab")?;
    let note = arguments.required_string("note")?;
    let base = arguments.integer("base_version")?;
    let Some(additions) = arguments.get("add").and_then(Value::as_object) else {
        return Err(ToolFailure::refuse(
            "add must be an object with variants, cases, runs or cutoffs",
        ));
    };

    let published = canvases::append_to_lab(&canvas, &lab, additions, note, base, Author::Agent).await;

    published_answer(published, caller, Vec::new())
}

fn published_answer(
    published: Result<Published, DocumentError>,
    caller: &Caller,
    mut warnings: Vec<String>,
) -> ToolResult {
    let published = match published {
        Ok(published) => published,
        Err(DocumentError::Invalid(errors)) => {
            return Err(ToolFailure::Refused(json!({ "ok": false, "errors": errors })));
        }
        Err(DocumentError::Failed(error)) => return Err(error.into()),
    };
    refresh_thumbnail_later(published.canvas.id);
    warnings.extend(published.warnings);

    Ok(json!({
        "slug": published.canvas.slug,
        "version": published.version.number,
        "url": canvas_url(&caller.team, &published.canvas.slug),
        "warnings": warnings,
        "changes": published.version.changes,
    }))
}

pub async fn list(arguments: &Arguments, caller: &Caller) -> ToolResult {
    let query = arguments.string("query")?.map(|query| query.to_lowercase());
    let kind = arguments.string("kind")?;
    let project = arguments.string("project")?;

    let canvases: Vec<ListedCanvas> = CanvasSummary::of_team(&caller.team)
        .await?
        .into_iter()
        .filter(|canvas| kind.is_none() || canvas.kind == kind)
        .filter(|canvas| project.is_none() || canvas.project == project)
        .filter(|canvas| query.as_deref().is_none_or(|query| mentions(canvas, query)))
        .map(|summary| ListedCanvas {
            url: canvas_url(&caller.team, &summary.slug),
            summary,
        })
        .collect();

    to_value(canvases)
}

pub async fn get(arguments: &Arguments, caller: &Caller) -> ToolResult {
    let canvas = find_canvas(arguments, caller).await?;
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
        "url": format!("{}?v={}", canvas_url(&caller.team, &canvas.slug), version.number),
        "versions": versions,
    });

    match local_only(arguments.string("write_to")?, "write_to", caller)? {
        Some(destination) => {
            result["written"] = write_draft(&version, &absolute_path("write_to", &destination)?).await?
        }
        None => {
            result["document"] = version.document.clone();
            if !caller.local_files {
                result["transcript"] = version.transcript.clone().unwrap_or(Value::Null);
            }
        }
    }

    Ok(result)
}

pub async fn check(arguments: &Arguments, caller: &Caller) -> ToolResult {
    let mut canvas = find_canvas(arguments, caller).await?;
    let version = find_version(&canvas, arguments).await?;
    let frames = arguments.boolean("frames")?.unwrap_or(false);
    let result = canvases::check(&mut canvas, &version, frames).await?;

    if caller.local_files {
        return to_value(result);
    }

    let shots = &result.screenshots;
    let mut attached = vec![shots.overview.clone(), shots.mobile.clone()];
    attached.extend(shots.frames.values().take(MAX_ATTACHED_FRAMES).cloned());
    let images: Vec<String> = ["overview".to_owned(), "mobile".to_owned()]
        .into_iter()
        .chain(
            shots
                .frames
                .keys()
                .take(MAX_ATTACHED_FRAMES)
                .map(|id| format!("frame {id}")),
        )
        .collect();

    Ok(json!({
        "ok": result.ok,
        "problems": result.problems,
        "warnings": result.warnings,
        "report": result.report,
        "images": images,
        ATTACHED_IMAGES: attached,
    }))
}

pub async fn export(arguments: &Arguments, caller: &Caller) -> ToolResult {
    let default = if caller.local_files { "local" } else { "link" };
    let destination = arguments.string("destination")?.unwrap_or_else(|| default.to_owned());
    let canvas = find_canvas(arguments, caller).await?;
    let version = find_version(&canvas, arguments).await?;
    let lang = arguments.string("lang")?;
    if let Some(lang) = lang.as_deref()
        && !languages_of(&version.document).contains(&lang)
    {
        let offered = languages_of(&version.document).join(", ");
        return Err(ToolFailure::refuse(format!(
            "lang \"{lang}\" is not in this version. It has: {offered}."
        )));
    }
    let lang = lang.as_deref();

    match destination.as_str() {
        "local" if caller.local_files => export_to_disk(&canvas, &version, arguments, lang).await,
        "link" => export_link(&caller.team, &canvas, &version, lang),
        "waifuvault" => export_to_vault(&canvas, &version, lang).await,
        other => Err(ToolFailure::refuse(format!(
            "destination \"{other}\" does not exist here. Use {}.",
            if caller.local_files {
                "local, link or waifuvault"
            } else {
                "link or waifuvault"
            }
        ))),
    }
}

/// A signed link to the version's HTML that works for one hour, without a session.
fn export_link(team: &Team, canvas: &Canvas, version: &CanvasVersion, lang: Option<&str>) -> ToolResult {
    let mut parameters = vec![
        ("team", team.slug.clone()),
        ("canvas", canvas.slug.clone()),
        ("v", version.number.to_string()),
    ];
    if let Some(lang) = lang {
        parameters.push(("lang", lang.to_owned()));
    }
    let link = url::temporary_signed_route(canvas_exports::show, 1.hours(), parameters)?;

    Ok(json!({ "url": link, "expires_in": "1 hour" }))
}

async fn export_to_disk(
    canvas: &Canvas,
    version: &CanvasVersion,
    arguments: &Arguments,
    lang: Option<&str>,
) -> ToolResult {
    let html = match canvases::export(canvas, version, lang).await {
        Ok(html) => html,
        Err(missing @ ExportError::MissingBuild) => return Err(ToolFailure::refuse(missing.to_string())),
        Err(ExportError::Failed(error)) => return Err(error.into()),
    };

    let name = match lang {
        Some(lang) => format!("{}-v{}-{lang}.html", canvas.slug, version.number),
        None => format!("{}-v{}.html", canvas.slug, version.number),
    };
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

async fn export_to_vault(canvas: &Canvas, version: &CanvasVersion, lang: Option<&str>) -> ToolResult {
    let uploaded = canvases::upload_export(canvas, version, lang)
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

/// The document language and each language it has a translation for.
fn languages_of(document: &Value) -> Vec<&str> {
    let own = canvas::document_lang(document);
    let translated = document
        .get("translations")
        .and_then(Value::as_object)
        .into_iter()
        .flat_map(|translations| translations.keys().map(String::as_str))
        .filter(|lang| *lang != own);

    std::iter::once(own).chain(translated).collect()
}

pub async fn find_canvas(arguments: &Arguments, caller: &Caller) -> Result<Canvas, ToolFailure> {
    let slug = arguments.required_string("slug")?;

    caller
        .team
        .canvases()
        .filter(Canvas::slug.eq(&slug))
        .first()
        .await?
        .ok_or_else(|| ToolFailure::refuse(format!("the canvas \"{slug}\" does not exist. See canvas_list.")))
}

pub fn canvas_url(team: &Team, slug: &str) -> String {
    route!(canvas_pages::show, team = &team.slug, canvas = slug)
        .unwrap_or_else(|_| format!("{}/t/{}/c/{slug}", laravel::config().app.url, team.slug))
}

/// The value of a field that names a file on this machine, refused when the agent is remote.
fn local_only(value: Option<String>, field: &str, caller: &Caller) -> Result<Option<String>, ToolFailure> {
    match value {
        Some(_) if !caller.local_files => Err(ToolFailure::refuse(format!(
            "{field} names a file on the server, which a remote agent cannot use. Leave it out."
        ))),
        value => Ok(value),
    }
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

/// The draft from `path`, or from `document` with an optional `base_dir` or inline `transcript`.
async fn draft(arguments: &Arguments, caller: &Caller) -> Result<Draft, ToolFailure> {
    let path = local_only(arguments.string("path")?, "path", caller)?;
    let base_dir = local_only(arguments.string("base_dir")?, "base_dir", caller)?;

    if let Some(path) = path {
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
        None if caller.local_files => {
            return Err(ToolFailure::refuse(
                "send path (absolute path of the canvas.json) or document",
            ));
        }
        None => return Err(ToolFailure::refuse("send document")),
    };

    let mut draft = Draft::new(document);
    if let Some(transcript) = arguments.get("transcript") {
        let raw = match transcript {
            Value::String(text) => text.clone(),
            other => other.to_string(),
        };
        draft = draft.with_inline_transcript(raw);
    }
    match base_dir {
        Some(base_dir) => Ok(draft.with_base_dir(absolute_path("base_dir", &base_dir)?)),
        None => Ok(draft),
    }
}

async fn existing_canvas_warning(team: &Team, document: &Value) -> Result<Option<String>, ToolFailure> {
    let Some(slug) = slug(document) else {
        return Ok(None);
    };
    let Some(canvas) = team.canvases().filter(Canvas::slug.eq(&slug)).first().await? else {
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

fn refresh_thumbnail_later(canvas_id: i64) {
    let is_server = foundation::host().is_some_and(|host| host.is_server());
    if !is_server {
        return;
    }

    let scheduled = task::background(async move {
        if let Err(error) = canvases::refresh_thumbnail(canvas_id).await {
            tracing::warn!(canvas_id, %error, "thumbnail not refreshed");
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
