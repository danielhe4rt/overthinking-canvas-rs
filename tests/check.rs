mod common;

use std::path::PathBuf;

use app::models::Canvas;
use common::{publish, standup, temporary_base_path};
use laravel::process::{self, Invocation, ProcessFake};
use laravel::testing::prelude::*;
use serde_json::Value;

fn app_on(base_path: PathBuf) -> Application {
    app::testing::configure()
        .with_env("APP_BASE_PATH", base_path.to_string_lossy().into_owned())
        .with_env("DATABASE_URL", "sqlite::memory:")
        .create()
}

fn app_with_storage() -> Application {
    app_on(storage())
}

fn storage() -> PathBuf {
    temporary_base_path("check", &[])
}

/// The DOM Chromium dumps after the engine wrote its report, escaped the way Chromium escapes
/// attribute values.
fn dumped_dom(report: &Value) -> String {
    let escaped = report
        .to_string()
        .replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");

    format!(r#"<html lang="en" data-booted="1" data-report="{escaped}"><head></head><body></body></html>"#)
}

/// Publishes the stand-up under its own slug, so tests running at the same time never share a
/// checks folder.
async fn publish_as(name: &str) -> String {
    let mut document = standup();
    document["meta"]["slug"] = json!(name);
    publish(document).await;

    format!("2026-12-01-{name}")
}

/// How many Chromium runs passed `flag`, such as `--dump-dom` or `--screenshot`.
fn runs_with(processes: &ProcessFake, flag: &str) -> usize {
    processes
        .ran()
        .iter()
        .filter(|process| {
            process
                .arguments()
                .iter()
                .any(|argument| argument.to_string_lossy().starts_with(flag))
        })
        .count()
}

fn clean_report() -> Value {
    json!({
        "booted": true,
        "viewport": { "w": 1600, "h": 1000 },
        "frames": 6,
        "overview_zoom": 0.21,
        "aspect": 1.58,
        "overlaps": [],
        "overflow": [],
        "cut_labels": [],
        "warnings": ["owner \"ana\" does not exist in <people> & co"],
    })
}

/// Fakes Chromium: `--dump-dom` prints `dom` (and `stderr`), and `--screenshot` writes a file.
fn fake_chromium(dom: String, stderr: &str) -> ProcessFake {
    process::fake()
        .with(
            "*--dump-dom*",
            process::result().output(dom).error_output(stderr.to_owned()),
        )
        .with("*--screenshot=*", |invocation: &Invocation| {
            let file = invocation
                .arguments()
                .iter()
                .find_map(|argument| argument.to_str()?.strip_prefix("--screenshot=").map(PathBuf::from))
                .expect("a screenshot path");
            std::fs::write(file, b"\x89PNG fake").expect("the screenshot can be written");

            process::result()
        })
        .prevent_stray_processes()
}

async fn check(app: &Application, arguments: Value) -> (Value, bool) {
    let response = app
        .post(common::mcp_endpoint().await)
        .json(json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "tools/call",
            "params": { "name": "canvas_check", "arguments": arguments },
        }))
        .await;
    response.assert_ok();
    let body = response.json();
    let text = body["result"]["content"][0]["text"].as_str().expect("text content");

    (
        serde_json::from_str(text).unwrap(),
        body["result"]["isError"] == json!(true),
    )
}

#[laravel::test(app = app_with_storage)]
async fn a_clean_report_passes_and_refreshes_the_thumbnail(app: Application) -> laravel::Result<()> {
    let slug = publish_as("clean").await;
    let processes = fake_chromium(dumped_dom(&clean_report()), "");

    let (result, is_error) = check(&app, json!({ "slug": slug })).await;

    assert!(!is_error, "{result}");
    assert_eq!(result["ok"], true, "{result}");
    assert_eq!(result["problems"], json!([]));
    assert_eq!(
        result["warnings"],
        json!(["owner \"ana\" does not exist in <people> & co"])
    );
    assert_eq!(result["report"]["overview_zoom"], 0.21);

    let folder = storage().join(format!("storage/app/checks/1/{slug}/v1"));
    for (name, file) in [
        ("overview", "overview.png"),
        ("thumb", "thumb.png"),
        ("mobile", "mobile.png"),
    ] {
        assert_eq!(
            result["screenshots"][name],
            folder.join(file).to_string_lossy().as_ref()
        );
        assert!(folder.join(file).exists(), "{file}");
    }
    assert_eq!(result["screenshots"]["frames"], json!({}));

    assert_eq!(runs_with(&processes, "--dump-dom"), 1);
    assert_eq!(runs_with(&processes, "--screenshot="), 4);
    processes.assert_ran_where(|process| {
        let arguments: Vec<_> = process
            .arguments()
            .iter()
            .map(|argument| argument.to_string_lossy())
            .collect();
        process.program() == "/usr/bin/chromium"
            && arguments.contains(&"--headless=new".into())
            && arguments.contains(&"--window-size=1200,750".into())
            && arguments.last().is_some_and(|url| {
                let signed_view = format!("http://127.0.0.1:8090/t/studio/c/{slug}/view?v=1&check=1&expires=");
                url.starts_with(&signed_view) && url.contains("&signature=") && url.ends_with("#thumb")
            })
    });

    let canvas = Canvas::first_where(Canvas::slug.eq(&slug))
        .await?
        .expect("the canvas exists");
    assert_eq!(
        canvas.thumb_path.as_deref(),
        Some("storage/app/thumbs/1/2026-12-01-clean.png")
    );
    assert!(storage().join("storage/app/thumbs/1/2026-12-01-clean.png").exists());
    assert_eq!(
        canvas.thumb_dark_path.as_deref(),
        Some("storage/app/thumbs/1/2026-12-01-clean.dark.png")
    );
    assert!(
        storage()
            .join("storage/app/thumbs/1/2026-12-01-clean.dark.png")
            .exists()
    );

    Ok(())
}

#[laravel::test(app = app_with_storage)]
async fn layout_problems_and_js_errors_fail_the_check(app: Application) {
    let slug = publish_as("problems").await;
    let mut report = clean_report();
    report["overview_zoom"] = json!(0.05);
    report["aspect"] = json!(3.1);
    report["overlaps"] = json!([["abertura", "quinta"]]);
    report["overflow"] = json!([{ "frame": "riscos", "anchor": "/frames/4/body/0", "scroll": 920, "client": 880 }]);
    report["cut_labels"] = json!([{ "label": "blocks", "from": "fila", "to": "acoes", "frame": "mensagem" }]);
    let stderr = "[1:1:1201/120000.000:INFO:CONSOLE:12] \"Uncaught TypeError: x is undefined\", source: http://127.0.0.1:8090/build/engine.js (12)\n";
    let _processes = fake_chromium(dumped_dom(&report), stderr);

    let (result, _) = check(&app, json!({ "slug": slug })).await;

    assert_eq!(result["ok"], false);
    let problems: Vec<&str> = result["problems"]
        .as_array()
        .unwrap()
        .iter()
        .map(|problem| problem.as_str().unwrap())
        .collect();
    let mentions = |text: &str| problems.iter().any(|problem| problem.contains(text));
    assert!(mentions("overview zoom 0.05 below 0.12"), "{problems:?}");
    assert!(mentions("overall aspect ratio 3.1 outside 0.9 to 2.6"), "{problems:?}");
    assert!(mentions("overlapping frames: abertura and quinta"), "{problems:?}");
    assert!(
        mentions("content overflows in frame riscos (/frames/4/body/0)"),
        "{problems:?}"
    );
    assert!(
        mentions("link label \"blocks\" (fila → acoes) sits under frame mensagem"),
        "{problems:?}"
    );
    assert!(
        mentions("JS error: \"Uncaught TypeError: x is undefined\""),
        "{problems:?}"
    );
    assert_eq!(problems.len(), 6, "{problems:?}");
}

#[laravel::test(app = app_with_storage)]
async fn a_missing_report_means_the_engine_did_not_boot(app: Application) {
    let slug = publish_as("no-report").await;
    let dom =
        r#"<html lang="en" data-error="missing &lt;script id=&quot;canvas-payload&quot;&gt;"><body></body></html>"#;
    let _processes = fake_chromium(dom.to_owned(), "");

    let (result, _) = check(&app, json!({ "slug": slug })).await;

    assert_eq!(result["ok"], false);
    assert_eq!(
        result["problems"],
        json!([
            "the canvas did not open: missing <script id=\"canvas-payload\">",
            "the engine did not write the report (data-report): the canvas did not finish opening",
        ])
    );
    assert_eq!(result["report"], json!(null));
}

#[laravel::test(app = app_with_storage)]
async fn frames_get_one_screenshot_each(app: Application) {
    let slug = publish_as("frames").await;
    let processes = fake_chromium(dumped_dom(&clean_report()), "");

    let (result, _) = check(&app, json!({ "slug": slug, "frames": true })).await;

    assert_eq!(result["ok"], true, "{result}");
    let frames = result["screenshots"]["frames"].as_object().unwrap();
    let ids: Vec<&str> = frames.keys().map(String::as_str).collect();
    assert_eq!(ids, ["abertura", "acoes", "fila", "mensagem", "quinta", "riscos"]);
    let folder = storage().join(format!("storage/app/checks/1/{slug}/v1/frames"));
    assert_eq!(frames["riscos"], folder.join("riscos.png").to_string_lossy().as_ref());
    assert_eq!(runs_with(&processes, "--screenshot="), 10);
    processes.assert_ran_where(|process| {
        process
            .arguments()
            .last()
            .is_some_and(|url| url.to_string_lossy().ends_with("#riscos"))
    });
}

#[laravel::test(app = app_with_storage)]
async fn a_chromium_that_cannot_start_is_a_problem(app: Application) {
    let slug = publish_as("no-chromium").await;
    let _processes = process::fake()
        .with("*", process::result().failed_to_start(std::io::ErrorKind::NotFound))
        .prevent_stray_processes();

    let (result, is_error) = check(&app, json!({ "slug": slug })).await;

    assert!(!is_error);
    assert_eq!(result["ok"], false);
    assert!(
        result["problems"][0]
            .as_str()
            .unwrap()
            .starts_with("measurement: could not run Chromium (/usr/bin/chromium)"),
        "{result}"
    );
}

#[laravel::test(app = app_with_storage)]
async fn checking_an_unknown_canvas_or_version_is_refused(app: Application) {
    let slug = publish_as("refused").await;
    let processes = process::fake();

    let (unknown, is_error) = check(&app, json!({ "slug": "2026-12-01-nothing" })).await;
    assert!(is_error);
    assert_eq!(
        unknown["error"],
        "the canvas \"2026-12-01-nothing\" does not exist. See canvas_list."
    );

    let (missing, is_error) = check(&app, json!({ "slug": slug, "version": 3 })).await;
    assert!(is_error);
    assert_eq!(
        missing["error"],
        "v3 does not exist in 2026-12-01-refused (the latest is v1)"
    );
    processes.assert_nothing_ran();
}

#[laravel::test(app = app_with_storage)]
async fn publishing_outside_the_server_does_not_take_a_thumbnail(app: Application) {
    let processes = process::fake();

    app.post(common::mcp_endpoint().await)
        .json(json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "tools/call",
            "params": { "name": "canvas_publish", "arguments": { "document": standup() } },
        }))
        .await
        .assert_ok()
        .assert_json_path("result.content.0.type", "text");

    processes.assert_nothing_ran();
}
