use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use laravel::model::update;
use laravel::prelude::*;
use laravel::process::Process;
use laravel::task;
use laravel::url;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::config::chromium::Chromium;
use crate::http::handlers::canvas_views;
use crate::models::{Canvas, CanvasVersion};
use crate::support::canvas::frame_ids;

const MIN_OVERVIEW_ZOOM: f64 = 0.12;
const MIN_ASPECT: f64 = 0.9;
const MAX_ASPECT: f64 = 2.6;
const PARALLEL_BROWSERS: usize = 4;

const DESKTOP: Viewport = Viewport {
    width: 1600,
    height: 1000,
};
const THUMB: Viewport = Viewport {
    width: 1200,
    height: 750,
};
const MOBILE: Viewport = Viewport {
    width: 390,
    height: 844,
};

const DARK_THUMB_HASH: &str = "thumb&dark";

static PROFILES: AtomicU64 = AtomicU64::new(0);

/// What the headless browser saw on a version: the problems that block it, the warnings to read,
/// the engine's own report, and the absolute paths of the screenshots.
#[derive(Clone, Debug, Serialize)]
pub struct CheckResult {
    pub ok: bool,
    pub problems: Vec<String>,
    pub warnings: Vec<String>,
    pub report: Option<Value>,
    pub screenshots: Screenshots,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Screenshots {
    pub overview: String,
    pub thumb: String,
    pub mobile: String,
    pub frames: BTreeMap<String, String>,
}

/// Opens the version in headless Chromium through this server's `/view?check=1`, reads the
/// engine's report, and takes the overview, thumbnail, and mobile screenshots (plus one per frame
/// when `frames` is set) into `storage/app/checks/{slug}/v{n}/`. Checking the latest version also
/// refreshes the canvas thumbnail.
pub async fn check(canvas: &mut Canvas, version: &CanvasVersion, frames: bool) -> laravel::Result<CheckResult> {
    let url = view_url(canvas, version).await?;
    let folder = absolute(laravel::config().app.storage_path(format!(
        "app/checks/{}/v{}",
        canvas.storage_key(),
        version.number
    )))?;
    reset_folder(&folder).await?;

    let mut shots = vec![
        Shot::new("overview.png", DESKTOP, None, &folder),
        Shot::new("thumb.png", THUMB, Some("thumb"), &folder),
        Shot::new("mobile.png", MOBILE, Some("lista"), &folder),
        Shot::new("thumb-dark.png", THUMB, Some(DARK_THUMB_HASH), &folder),
    ];
    let fixed_shots = shots.len();
    if frames {
        tokio::fs::create_dir_all(folder.join("frames")).await?;
        for id in frame_ids(&version.document) {
            shots.push(Shot::new(&format!("frames/{id}.png"), DESKTOP, Some(id), &folder));
        }
    }

    let (measurement, captures) = task::join!(
        chromium(&url, DESKTOP, Output::Dom),
        task::map(&shots, PARALLEL_BROWSERS, async |shot| {
            let target = with_hash(&url, shot.hash.as_deref());
            Ok::<_, laravel::Error>(chromium(&target, shot.viewport, Output::Screenshot(&shot.file)).await)
        }),
    );
    let captures = captures?;

    let mut problems = Vec::new();
    let mut js_errors = measurement.js_errors.clone();
    let report = read_report(&measurement, &mut problems);
    for (shot, capture) in shots.iter().zip(&captures) {
        js_errors.extend(capture.js_errors.iter().cloned());
        let is_missing = !tokio::fs::try_exists(&shot.file).await.unwrap_or(false);
        if let Some(failure) = &capture.failure {
            problems.push(format!("{}: {failure}", shot.name));
        } else if is_missing {
            problems.push(format!("{}: Chromium did not produce the screenshot", shot.name));
        }
    }
    dedup(&mut js_errors);
    problems.extend(js_errors.into_iter().map(|error| format!("JS error: {error}")));

    let mut warnings = Vec::new();
    if let Some((_, report)) = &report {
        problems.extend(layout_problems(report));
        warnings.extend(report.warnings.iter().cloned());
    }
    warnings.extend(version.warnings.0.iter().cloned());
    dedup(&mut warnings);

    let thumb = folder.join("thumb.png");
    let is_latest = version.number == canvas.current_version;
    if is_latest && tokio::fs::try_exists(&thumb).await.unwrap_or(false) {
        store_thumbnails(canvas, &thumb, &folder.join("thumb-dark.png")).await?;
    }

    let screenshots = Screenshots {
        overview: display(&shots[0].file),
        thumb: display(&shots[1].file),
        mobile: display(&shots[2].file),
        frames: shots[fixed_shots..]
            .iter()
            .filter_map(|shot| Some((shot.hash.clone()?, display(&shot.file))))
            .collect(),
    };

    Ok(CheckResult {
        ok: problems.is_empty(),
        problems,
        warnings,
        report: report.map(|(raw, _)| raw),
        screenshots,
    })
}

/// Takes only the thumbnail of the latest version and stores it as the canvas thumbnail. The
/// publish tool runs this in the background, so the list of canvases gets a picture without a
/// full check.
pub async fn refresh_thumbnail(canvas_id: i64) -> laravel::Result<()> {
    let Some(mut canvas) = Canvas::find(canvas_id).await? else {
        return Ok(());
    };
    let slug = canvas.slug.clone();
    let Some(version) = canvas.find_version(None).await? else {
        return Ok(());
    };

    let folder = absolute(
        laravel::config()
            .app
            .storage_path(format!("app/checks/{}", canvas.storage_key())),
    )?;
    tokio::fs::create_dir_all(&folder).await?;
    let light = folder.join("thumb.png");
    let dark = folder.join("thumb-dark.png");
    let url = view_url(&canvas, &version).await?;
    let light_url = with_hash(&url, Some("thumb"));
    let dark_url = with_hash(&url, Some(DARK_THUMB_HASH));
    let (light_capture, dark_capture) = task::join!(
        chromium(&light_url, THUMB, Output::Screenshot(&light)),
        chromium(&dark_url, THUMB, Output::Screenshot(&dark)),
    );
    if let Some(failure) = light_capture.failure.or(dark_capture.failure) {
        return Err(laravel::Error::msg(format!("thumbnail of {slug}: {failure}")));
    }

    store_thumbnails(&mut canvas, &light, &dark).await
}

#[derive(Clone, Copy, Debug)]
struct Viewport {
    width: u32,
    height: u32,
}

struct Shot {
    name: String,
    viewport: Viewport,
    hash: Option<String>,
    file: PathBuf,
}

impl Shot {
    fn new(name: &str, viewport: Viewport, hash: Option<&str>, folder: &Path) -> Self {
        Self {
            name: name.to_owned(),
            viewport,
            hash: hash.map(str::to_owned),
            file: folder.join(name),
        }
    }
}

enum Output<'a> {
    Dom,
    Screenshot(&'a Path),
}

/// One Chromium run: what it printed, the JavaScript errors it logged, and why it failed, if it did.
#[derive(Default)]
struct Capture {
    output: String,
    js_errors: Vec<String>,
    failure: Option<String>,
}

/// The fields of the engine's check report the problems come from. The raw JSON goes back to
/// the agent as is.
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Report {
    booted: bool,
    overview_zoom: Option<f64>,
    aspect: Option<f64>,
    overlaps: Vec<(String, String)>,
    overflow: Vec<Overflow>,
    cut_labels: Vec<CutLabel>,
    warnings: Vec<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Overflow {
    frame: String,
    anchor: String,
    scroll: f64,
    client: f64,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct CutLabel {
    label: String,
    from: String,
    to: String,
    frame: String,
}

async fn chromium(url: &str, viewport: Viewport, output: Output<'_>) -> Capture {
    let chromium = laravel::config().section::<Chromium>().path.clone();
    let profile = std::env::temp_dir().join(format!(
        "overthinking-canvas-{}-{}",
        std::process::id(),
        PROFILES.fetch_add(1, Ordering::Relaxed)
    ));
    let mut arguments = vec![
        chromium.clone(),
        "--headless=new".to_owned(),
        "--disable-gpu".to_owned(),
        "--hide-scrollbars".to_owned(),
        "--no-first-run".to_owned(),
        format!("--user-data-dir={}", profile.display()),
        "--virtual-time-budget=6000".to_owned(),
        "--enable-logging=stderr".to_owned(),
        format!("--window-size={},{}", viewport.width, viewport.height),
    ];
    arguments.push(match output {
        Output::Dom => "--dump-dom".to_owned(),
        Output::Screenshot(file) => format!("--screenshot={}", file.display()),
    });
    arguments.push(url.to_owned());

    let run = Process::new(arguments).timeout(60.seconds()).run().await;
    let _ = tokio::fs::remove_dir_all(&profile).await;

    let result = match run {
        Ok(result) => result,
        Err(error) => {
            return Capture {
                failure: Some(format!("could not run Chromium ({chromium}): {error}")),
                ..Capture::default()
            };
        }
    };

    let stderr = result.error_output();
    let failure = result.failed().then(|| {
        let last_line = stderr
            .lines()
            .rev()
            .find(|line| !line.trim().is_empty())
            .unwrap_or_default();
        format!(
            "Chromium exited with code {}: {last_line}",
            result
                .exit_code()
                .map_or_else(|| "?".to_owned(), |code| code.to_string())
        )
    });

    Capture {
        output: result.output().into_owned(),
        js_errors: js_errors(&stderr),
        failure,
    }
}

/// Reads the `data-report` the engine writes on `<html>` with `?check=1`, adding a problem when
/// it isn't there or the engine says it failed to open.
fn read_report(measurement: &Capture, problems: &mut Vec<String>) -> Option<(Value, Report)> {
    if let Some(failure) = &measurement.failure {
        problems.push(format!("measurement: {failure}"));
    }
    if let Some(error) = html_attribute(&measurement.output, "data-error") {
        problems.push(format!("the canvas did not open: {error}"));
    }

    let Some(raw) = html_attribute(&measurement.output, "data-report") else {
        problems
            .push("the engine did not write the report (data-report): the canvas did not finish opening".to_owned());
        return None;
    };
    let Ok(value) = serde_json::from_str::<Value>(&raw) else {
        problems.push("the engine report (data-report) is not JSON".to_owned());
        return None;
    };
    let report: Report = serde_json::from_value(value.clone()).unwrap_or_default();
    if !report.booted {
        problems.push("the engine did not finish opening (booted = false)".to_owned());
    }

    Some((value, report))
}

fn layout_problems(report: &Report) -> Vec<String> {
    let mut problems = Vec::new();

    if let Some(zoom) = report.overview_zoom
        && zoom < MIN_OVERVIEW_ZOOM
    {
        problems.push(format!(
            "overview zoom {zoom} below {MIN_OVERVIEW_ZOOM}: the frames are too small; use wider rows of similar height (layout.rows)"
        ));
    }

    if let Some(aspect) = report.aspect
        && !(MIN_ASPECT..=MAX_ASPECT).contains(&aspect)
    {
        problems.push(format!(
            "overall aspect ratio {aspect} outside {MIN_ASPECT} to {MAX_ASPECT}: move frames between the rows"
        ));
    }

    for (first, second) in &report.overlaps {
        problems.push(format!("overlapping frames: {first} and {second}"));
    }

    for overflow in &report.overflow {
        problems.push(format!(
            "content overflows in frame {} ({}): width {} fits in {}",
            overflow.frame, overflow.anchor, overflow.scroll, overflow.client
        ));
    }

    for cut in &report.cut_labels {
        problems.push(format!(
            "link label \"{}\" ({} → {}) sits under frame {}: shorten the label or move the frames closer",
            cut.label, cut.from, cut.to, cut.frame
        ));
    }

    problems
}

fn js_errors(stderr: &str) -> Vec<String> {
    stderr
        .lines()
        .filter(|line| line.contains("Uncaught") || line.contains(":ERROR:CONSOLE"))
        .map(|line| match line.split_once("] ") {
            Some((_, message)) => message.trim().to_owned(),
            None => line.trim().to_owned(),
        })
        .collect()
}

/// The decoded value of an attribute on the `<html>` tag of a DOM that Chromium dumped.
fn html_attribute(dom: &str, name: &str) -> Option<String> {
    let opening = dom.find("<html")?;
    let marker = format!(" {name}=\"");
    let start = opening + dom[opening..].find(&marker)? + marker.len();
    let length = dom[start..].find('"')?;

    Some(decode_entities(&dom[start..start + length]))
}

fn decode_entities(text: &str) -> String {
    let mut decoded = String::with_capacity(text.len());
    let mut rest = text;

    while let Some(start) = rest.find('&') {
        decoded.push_str(&rest[..start]);
        let tail = &rest[start..];
        let entity = tail
            .find(';')
            .filter(|end| *end <= 10)
            .and_then(|end| Some((entity_char(&tail[1..end])?, end)));
        match entity {
            Some((character, end)) => {
                decoded.push(character);
                rest = &tail[end + 1..];
            }
            None => {
                decoded.push('&');
                rest = &tail[1..];
            }
        }
    }
    decoded.push_str(rest);

    decoded
}

fn entity_char(name: &str) -> Option<char> {
    let code = match name {
        "amp" => return Some('&'),
        "quot" => return Some('"'),
        "lt" => return Some('<'),
        "gt" => return Some('>'),
        "apos" => return Some('\''),
        "nbsp" => return Some('\u{a0}'),
        _ => name.strip_prefix('#')?,
    };
    let number = match code.strip_prefix(['x', 'X']) {
        Some(hex) => u32::from_str_radix(hex, 16).ok()?,
        None => code.parse().ok()?,
    };

    char::from_u32(number)
}

async fn store_thumbnails(canvas: &mut Canvas, light: &Path, dark: &Path) -> laravel::Result<()> {
    let thumb_path = copy_thumbnail(light, canvas.thumbnail_path()).await?;
    let thumb_dark_path = copy_thumbnail(dark, canvas.dark_thumbnail_path()).await?;

    update!(canvas {
        thumb_path,
        thumb_dark_path
    })
    .await?;

    Ok(())
}

async fn copy_thumbnail(screenshot: &Path, thumbnail: String) -> laravel::Result<Option<String>> {
    if !tokio::fs::try_exists(screenshot).await.unwrap_or(false) {
        return Ok(None);
    }

    let destination = laravel::config().app.base_path.join(&thumbnail);
    if let Some(folder) = destination.parent() {
        tokio::fs::create_dir_all(folder).await?;
    }
    tokio::fs::copy(screenshot, &destination).await?;

    Ok(Some(thumbnail))
}

async fn reset_folder(folder: &Path) -> laravel::Result<()> {
    match tokio::fs::remove_dir_all(folder).await {
        Err(error) if error.kind() != ErrorKind::NotFound => return Err(error.into()),
        _ => {}
    }
    tokio::fs::create_dir_all(folder).await?;

    Ok(())
}

/// A signed link to the version's `/view`, so the headless browser gets in without a session.
async fn view_url(canvas: &Canvas, version: &CanvasVersion) -> laravel::Result<String> {
    let team = canvas.owner_team().await?;
    let parameters = vec![
        ("team", team.slug),
        ("canvas", canvas.slug.clone()),
        ("v", version.number.to_string()),
        ("check", "1".to_owned()),
    ];

    url::temporary_signed_route(canvas_views::show, 15.minutes(), parameters)
}

fn with_hash(url: &str, hash: Option<&str>) -> String {
    match hash {
        Some(hash) => format!("{url}#{hash}"),
        None => url.to_owned(),
    }
}

fn absolute(path: PathBuf) -> laravel::Result<PathBuf> {
    Ok(std::path::absolute(path)?)
}

fn display(path: &Path) -> String {
    path.display().to_string()
}

fn dedup(items: &mut Vec<String>) {
    let mut seen = Vec::with_capacity(items.len());
    items.retain(|item| {
        let is_new = !seen.contains(item);
        if is_new {
            seen.push(item.clone());
        }
        is_new
    });
}
