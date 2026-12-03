mod common;

use app::actions::canvases::{self, ExportUploadError};
use app::models::{Canvas, CanvasExport};
use common::{THEME_VIEW, member, publish, standup, temporary_base_path};
use laravel::http::Method;
use laravel::http::client::{self, HttpFake};
use laravel::testing::prelude::*;
use serde_json::Value;

const VAULT: &str = "https://waifuvault.test/rest/test-bucket";
const HOSTED_URL: &str = "https://waifuvault.moe/f/abc/2026-12-01-standup-v1.html";
const VIEWER: &str = "/t/studio/c/2026-12-01-standup?v=1";

fn vault() -> HttpFake {
    client::fake()
        .with(
            "waifuvault.test/*",
            json!({ "token": "tok-html", "url": HOSTED_URL, "retentionPeriod": "334 days" }),
        )
        .prevent_stray_requests()
}

fn app_on(base_path: std::path::PathBuf) -> Application {
    app::testing::configure()
        .with_env("APP_BASE_PATH", base_path.to_string_lossy().into_owned())
        .with_env("DATABASE_URL", "sqlite::memory:")
        .create()
}

fn app_without_build() -> Application {
    let root_view = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/resources/views/app.html")).unwrap();

    app_on(temporary_base_path(
        "exports-without-build",
        &[THEME_VIEW, ("resources/views/app.html", &root_view)],
    ))
}

fn app_with_build() -> Application {
    let root_view = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/resources/views/app.html")).unwrap();
    let template = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/resources/views/canvas.html")).unwrap();
    let manifest =
        br#"{ "resources/js/canvas/standalone.ts": { "file": "assets/engine.js", "css": ["assets/engine.css"] } }"#;

    app_on(temporary_base_path(
        "exports-with-build",
        &[
            THEME_VIEW,
            ("resources/views/app.html", &root_view),
            ("resources/views/canvas.html", &template),
            ("public/build/manifest.json", manifest),
            ("public/build/assets/engine.js", b"console.log('motor');"),
            ("public/build/assets/engine.css", b"body { margin: 0; }"),
        ],
    ))
}

async fn standup_canvas() -> Canvas {
    publish(standup()).await.canvas
}

/// Calls an MCP tool and returns the JSON in its text content, and whether it is an error.
async fn call(app: &Application, tool: &str, arguments: Value) -> (Value, bool) {
    let response = app
        .post(common::mcp_endpoint().await)
        .json(json!({
            "jsonrpc": "2.0",
            "id": 9,
            "method": "tools/call",
            "params": { "name": tool, "arguments": arguments },
        }))
        .await;
    response.assert_ok();

    let body = response.json();
    let text = body["result"]["content"][0]["text"]
        .as_str()
        .expect("the tool answers with text");

    (
        serde_json::from_str(text).expect("the text is JSON"),
        body["result"]["isError"] == json!(true),
    )
}

#[laravel::test(app = app_with_build)]
async fn an_export_is_put_once_per_version_and_html(app: Application) -> laravel::Result<()> {
    let http = vault();
    let canvas = standup_canvas().await;
    let version = canvas.find_version(Some(1)).await?.unwrap();

    let first = canvases::upload_export(&canvas, &version, None).await.unwrap();
    let again = canvases::upload_export(&canvas, &version, None).await.unwrap();

    assert!(!first.reused);
    assert!(again.reused);
    assert_eq!(again.export.id, first.export.id);
    assert_eq!(first.export.url, HOSTED_URL);
    assert_eq!(first.export.token.as_deref(), Some("tok-html"));
    assert_eq!(first.export.version_number, 1);
    assert_eq!(first.export.sha256.len(), 64);
    assert!(first.export.size > 0);

    http.assert_sent_count(1);
    http.assert_sent(|request| {
        let Some(file) = request.files().first() else {
            return false;
        };
        let html = String::from_utf8_lossy(file.contents());

        request.method() == Method::PUT
            && request.url() == VAULT
            && request.has_file("file", "2026-12-01-standup-v1.html")
            && file.content_type() == "text/html"
            && html.contains("console.log('motor');")
            && html.contains("canvas-payload")
    });
    app.assert_database_count("canvas_exports", 1).await;

    Ok(())
}

#[laravel::test(app = app_with_build)]
async fn each_version_gets_its_own_export(app: Application) -> laravel::Result<()> {
    let http = vault();
    let canvas = standup_canvas().await;
    publish(standup()).await;

    for number in [1, 2] {
        let version = canvas.find_version(Some(number)).await?.unwrap();
        canvases::upload_export(&canvas, &version, None).await.unwrap();
    }

    http.assert_sent_count(2);
    http.assert_sent(|request| request.has_file("file", "2026-12-01-standup-v2.html"));
    let numbers = CanvasExport::query()
        .order_by(CanvasExport::id)
        .pluck(CanvasExport::version_number)
        .await?;
    assert_eq!(numbers, [1, 2]);
    app.assert_database_count("canvas_exports", 2).await;

    Ok(())
}

#[laravel::test(app = app_without_build)]
async fn without_a_build_nothing_is_sent(app: Application) -> laravel::Result<()> {
    let http = vault();
    let canvas = standup_canvas().await;
    let version = canvas.find_version(None).await?.unwrap();

    let error = canvases::upload_export(&canvas, &version, None).await.unwrap_err();

    assert!(matches!(error, ExportUploadError::MissingBuild), "{error:?}");
    http.assert_nothing_sent();
    app.assert_database_empty("canvas_exports").await;

    Ok(())
}

#[laravel::test(app = app_with_build)]
async fn the_viewer_uploads_the_export_and_sees_the_link(app: Application) {
    let http = vault();
    standup_canvas().await;

    for _ in 0..2 {
        app.post("/t/studio/c/2026-12-01-standup/export-uploads")
            .acting_as(&member().await)
            .from(VIEWER)
            .form([("version", "1")])
            .await
            .assert_redirect_to(VIEWER)
            .assert_session_has("status", format!("export on WaifuVault: {HOSTED_URL}"));
    }

    http.assert_sent_count(1);
    app.assert_database_has(
        "canvas_exports",
        json!({ "version_number": 1, "url": HOSTED_URL, "token": "tok-html" }),
    )
    .await;

    app.get(VIEWER)
        .acting_as(&member().await)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Canvases/Show")
        .has_count("exports", 1)
        .equals("exports.0.version_number", 1)
        .equals("exports.0.url", HOSTED_URL)
        .has("exports.0.created_at");
}

#[laravel::test(app = app_with_build)]
async fn the_newest_export_comes_first(app: Application) {
    let _http = client::fake()
        .with(
            "waifuvault.test/*",
            client::sequence()
                .push(json!({ "url": "https://waifuvault.moe/f/1/v1.html" }))
                .push(json!({ "url": "https://waifuvault.moe/f/2/v2.html" })),
        )
        .prevent_stray_requests();
    standup_canvas().await;
    publish(standup()).await;

    for version in ["1", "2"] {
        app.post("/t/studio/c/2026-12-01-standup/export-uploads")
            .acting_as(&member().await)
            .from(VIEWER)
            .form([("version", version)])
            .await
            .assert_redirect_to(VIEWER);
    }

    app.get("/t/studio/c/2026-12-01-standup")
        .acting_as(&member().await)
        .await
        .assert_inertia()
        .has_count("exports", 2)
        .equals("exports.0.version_number", 2)
        .equals("exports.1.version_number", 1);
}

#[laravel::test(app = app_with_build)]
async fn the_upload_form_refuses_a_version_that_does_not_exist(app: Application) {
    let http = vault();
    standup_canvas().await;
    let member = member().await;
    let post = || {
        app.post("/t/studio/c/2026-12-01-standup/export-uploads")
            .acting_as(&member)
            .from(VIEWER)
            .header("accept", "application/json")
    };

    post()
        .form([("version", "9")])
        .await
        .assert_invalid_messages(&[("version", "v9 does not exist in this canvas.")]);
    post().form([("version", "")]).await.assert_invalid(&["version"]);
    post().form([("version", "abc")]).await.assert_invalid(&["version"]);

    http.assert_nothing_sent();
    app.assert_database_empty("canvas_exports").await;
}

#[laravel::test(app = app_with_build)]
async fn an_unknown_canvas_is_a_404(app: Application) {
    let http = vault();

    app.post("/t/studio/c/does-not-exist/export-uploads")
        .acting_as(&member().await)
        .form([("version", "1")])
        .await
        .assert_not_found();

    http.assert_nothing_sent();
}

#[laravel::test(app = app_without_build)]
async fn the_upload_form_explains_a_missing_build(app: Application) {
    let http = vault();
    standup_canvas().await;

    app.post("/t/studio/c/2026-12-01-standup/export-uploads")
        .acting_as(&member().await)
        .header("accept", "application/json")
        .form([("version", "1")])
        .await
        .assert_invalid_messages(&[("export", "npm run build")]);

    http.assert_nothing_sent();
}

#[laravel::test(app = app_with_build)]
async fn a_vault_failure_shows_on_the_form(app: Application) {
    let _http = client::fake()
        .with("waifuvault.test/*", client::response().status(502).body("bad gateway"))
        .prevent_stray_requests();
    standup_canvas().await;

    app.post("/t/studio/c/2026-12-01-standup/export-uploads")
        .acting_as(&member().await)
        .header("accept", "application/json")
        .form([("version", "1")])
        .await
        .assert_invalid_messages(&[("export", "WaifuVault answered 502: bad gateway")]);

    app.assert_database_empty("canvas_exports").await;
}

#[laravel::test(app = app_with_build)]
async fn the_agent_uploads_the_export_to_the_vault(app: Application) {
    let http = vault();
    standup_canvas().await;
    let arguments = json!({ "slug": "2026-12-01-standup", "destination": "waifuvault", "write_to": "/not/used" });

    let (first, is_error) = call(&app, "canvas_export", arguments.clone()).await;
    assert!(!is_error, "{first}");
    assert_eq!(first["url"], HOSTED_URL);
    assert_eq!(first["reused"], false);
    assert!(first["bytes"].as_i64().unwrap() > 0);
    assert!(first.get("path").is_none());

    let (again, is_error) = call(&app, "canvas_export", arguments).await;
    assert!(!is_error, "{again}");
    assert_eq!(again["url"], HOSTED_URL);
    assert_eq!(again["reused"], true);
    assert_eq!(again["bytes"], first["bytes"]);

    http.assert_sent_count(1);
}

#[laravel::test(app = app_with_build)]
async fn the_agent_still_exports_to_disk_by_name(app: Application) {
    let http = vault();
    standup_canvas().await;
    let folder = temporary_base_path("exports-local-destination", &[]);

    let (result, is_error) = call(
        &app,
        "canvas_export",
        json!({ "slug": "2026-12-01-standup", "destination": "local", "write_to": folder.to_string_lossy() }),
    )
    .await;

    assert!(!is_error, "{result}");
    let file = folder.join("2026-12-01-standup-v1.html");
    assert_eq!(result["path"], file.to_string_lossy().as_ref());
    assert!(result["bytes"].as_u64().unwrap() > 0);
    assert!(std::fs::read_to_string(file).unwrap().contains("console.log('motor');"));
    http.assert_nothing_sent();
    app.assert_database_empty("canvas_exports").await;
}

#[laravel::test(app = app_with_build)]
async fn the_agent_gets_an_error_for_an_unknown_destination(app: Application) {
    let http = vault();
    standup_canvas().await;

    let (result, is_error) = call(
        &app,
        "canvas_export",
        json!({ "slug": "2026-12-01-standup", "destination": "s3" }),
    )
    .await;

    assert!(is_error);
    assert_eq!(
        result["error"],
        "destination \"s3\" does not exist here. Use local, link or waifuvault."
    );
    http.assert_nothing_sent();
}

#[laravel::test(app = app_without_build)]
async fn the_agent_hears_about_a_missing_build(app: Application) {
    let http = vault();
    standup_canvas().await;

    let (result, is_error) = call(
        &app,
        "canvas_export",
        json!({ "slug": "2026-12-01-standup", "destination": "waifuvault" }),
    )
    .await;

    assert!(is_error);
    assert_eq!(result["error"], "Run `npm run build`.");
    http.assert_nothing_sent();
}
