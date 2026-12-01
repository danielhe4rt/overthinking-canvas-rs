use std::path::{Component, Path, PathBuf};
use std::sync::LazyLock;

use laravel::prelude::*;
use laravel::view::{Html, View};
use regex::Regex;
use serde_json::Value;

use super::payload::EnginePayload;

/// The Vite entry of the canvas engine. Its build is one chunk, without `imports`.
pub const ENGINE_ENTRY: &str = "resources/js/canvas/standalone.ts";

static CLOSING_SCRIPT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)</(script)").expect("valid regex"));
static CLOSING_STYLE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)</(style)").expect("valid regex"));

/// The built engine, read from the Vite manifest, to inline in an exported page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EngineAssets {
    pub script: String,
    pub styles: Vec<String>,
}

impl EngineAssets {
    /// Reads the engine's JS and CSS from `public/build`. `None` when the manifest, its engine
    /// entry, or one of the entry's files is missing, which means `npm run build` hasn't run.
    pub async fn from_build() -> Option<Self> {
        let build = laravel::config().app.public_path("build");
        let manifest = read_manifest(&build).await?;
        let entry = manifest.get(ENGINE_ENTRY)?;

        let script = read_built(&build, entry.get("file")?.as_str()?).await?;
        let mut styles = Vec::new();
        for file in entry.get("css").and_then(Value::as_array).into_iter().flatten() {
            styles.push(read_built(&build, file.as_str()?).await?);
        }

        Some(Self { script, styles })
    }
}

/// The page that boots the engine (`resources/views/canvas.html`). Without assets, it loads the
/// engine through Vite; with them, it inlines the engine so the file works on its own.
pub fn engine_view(document: &Value, payload: &EnginePayload<'_>, assets: Option<EngineAssets>) -> View {
    let title = document
        .pointer("/meta/title")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let inline = assets.is_some();
    let page = view("canvas", data! { title, inline }).with_html("payload", Html::raw(payload.to_script_json()));

    let Some(assets) = assets else {
        return page;
    };
    let script = CLOSING_SCRIPT.replace_all(&assets.script, r"<\/$1").into_owned();
    let styles = assets
        .styles
        .iter()
        .map(|css| CLOSING_STYLE.replace_all(css, r"<\/$1").into_owned())
        .collect::<Vec<_>>()
        .join("\n");

    page.with_html("script", Html::raw(script))
        .with_html("styles", Html::raw(styles))
}

async fn read_manifest(build: &Path) -> Option<Value> {
    for candidate in [build.join("manifest.json"), build.join(".vite/manifest.json")] {
        if let Ok(raw) = tokio::fs::read_to_string(&candidate).await {
            return serde_json::from_str(&raw).ok();
        }
    }

    None
}

async fn read_built(build: &Path, file: &str) -> Option<String> {
    let relative = PathBuf::from(file);
    let stays_in_build = relative.components().all(|part| matches!(part, Component::Normal(_)));
    if !stays_in_build {
        return None;
    }

    tokio::fs::read_to_string(build.join(relative)).await.ok()
}
