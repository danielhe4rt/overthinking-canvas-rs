mod common;

use app::actions::canvases;
use app::models::{Canvas, Question};
use common::{THEME_VIEW, engine_payload, member, publish, standup, temporary_base_path};
use laravel::model::update;
use laravel::testing::prelude::*;

const ENGINE_MANIFEST: &str = r#"{
  "resources/js/canvas/standalone.ts": {
    "file": "assets/standalone-test.js",
    "css": ["assets/standalone-test.css"],
    "isEntry": true
  }
}"#;

fn app_on(base_path: std::path::PathBuf) -> Application {
    app::testing::configure()
        .with_env("APP_BASE_PATH", base_path.to_string_lossy().into_owned())
        .with_env("DATABASE_URL", "sqlite::memory:")
        .create()
}

fn app_without_build() -> Application {
    app_on(temporary_base_path("without-build", &[]))
}

fn app_with_build() -> Application {
    let template = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/resources/views/canvas.html")).unwrap();

    app_on(temporary_base_path(
        "with-build",
        &[
            THEME_VIEW,
            ("resources/views/canvas.html", &template),
            ("public/build/manifest.json", ENGINE_MANIFEST.as_bytes()),
            (
                "public/build/assets/standalone-test.js",
                br#"console.log("</script>");"#,
            ),
            (
                "public/build/assets/standalone-test.css",
                b"body { background: #f3efe6; }",
            ),
        ],
    ))
}

fn app_with_thumbnails() -> Application {
    let root_view = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/resources/views/app.html")).unwrap();

    app_on(temporary_base_path(
        "thumbnails",
        &[
            THEME_VIEW,
            ("resources/views/app.html", &root_view),
            ("storage/app/thumbs/1/2026-12-01-standup.png", b"\x89PNG fake"),
            ("storage/app/thumbs/1/2026-12-01-standup.dark.png", b"\x89PNG dark"),
            ("storage/app/secret.png", b"\x89PNG secret"),
        ],
    ))
}

#[laravel::test]
async fn the_list_shows_every_canvas_newest_date_first(app: Application) -> laravel::Result<()> {
    let older = publish(standup()).await;
    let mut kickoff = standup();
    kickoff["meta"]["slug"] = json!("kickoff");
    kickoff["meta"]["date"] = json!("2026-12-05");
    kickoff["meta"]["title"] = json!("Kickoff Acme");
    publish(kickoff).await;
    canvases::ask(&older.canvas, 1, "/frames/0", "so?", None).await?;

    app.get("/t/studio")
        .acting_as(&member().await)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Canvases/Index")
        .has_count("canvases", 2)
        .equals("canvases.0.slug", "2026-12-05-kickoff")
        .equals("canvases.0.open_questions", 0)
        .first("canvases", |canvas| {
            canvas
                .equals("title", "Kickoff Acme")
                .equals("date", "2026-12-05")
                .equals("kind", "meeting")
                .equals("project", "acme")
                .equals("tags", json!(["daily", "daily-report"]))
                .equals(
                    "people.0",
                    json!({ "id": "daniel", "name": "Daniel Reis", "color": "#3567d6" }),
                )
                .equals("frame_count", 6)
                .equals("action_count", 3)
                .equals("has_transcript", false)
                .equals("current_version", 1)
                .equals("thumb_url", json!(null))
                .has("summary")
                .has("updated_at")
                .etc()
        })
        .equals("canvases.1.slug", "2026-12-01-standup")
        .equals("canvases.1.open_questions", 1);

    Ok(())
}

#[laravel::test]
async fn the_list_is_empty_without_canvases(app: Application) {
    app.get("/t/studio")
        .acting_as(&member().await)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("canvases", 0);
}

#[laravel::test]
async fn the_viewer_page_carries_the_version_and_its_history(app: Application) -> laravel::Result<()> {
    let published = publish(standup()).await;
    let question = canvases::ask(&published.canvas, 1, "/frames/0", "so?", None).await?;
    publish(standup()).await;

    app.get(format!("/t/studio/c/2026-12-01-standup?v=1&q={}", question.id))
        .acting_as(&member().await)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Canvases/Show")
        .equals("canvas.slug", "2026-12-01-standup")
        .equals("canvas.current_version", 2)
        .equals("canvas.open_questions", 1)
        .equals("version.number", 1)
        .equals("version.author", "agent")
        .equals("version.changes.added.0", "abertura")
        .has("version.created_at")
        .has("version.warnings")
        .has("version.note")
        .equals("versions.0.number", 2)
        .equals("versions.1.number", 1)
        .equals("questions.0.label", "Stand-up of 01/12")
        .equals("questions.0.status", "open")
        .equals("questions.0.replies", json!([]))
        .equals("view_url", "/t/studio/c/2026-12-01-standup/view?v=1&embed=1")
        .equals("export_url", "/t/studio/c/2026-12-01-standup/export?v=1")
        .equals("exports", json!([]))
        .equals("focus_question", question.id);

    app.get("/t/studio/c/2026-12-01-standup?q=999999")
        .acting_as(&member().await)
        .await
        .assert_inertia()
        .equals("version.number", 2)
        .equals("focus_question", json!(null));

    Ok(())
}

#[laravel::test]
async fn an_unknown_version_or_canvas_is_a_404(app: Application) {
    publish(standup()).await;

    app.get("/t/studio/c/2026-12-01-standup?v=9")
        .acting_as(&member().await)
        .await
        .assert_not_found();
    app.get("/t/studio/c/2026-12-01-standup/view?v=9")
        .acting_as(&member().await)
        .await
        .assert_not_found();
    app.get("/t/studio/c/2026-12-01-standup/export?v=9")
        .acting_as(&member().await)
        .await
        .assert_not_found();
    app.get("/t/studio/c/does-not-exist")
        .acting_as(&member().await)
        .await
        .assert_not_found();
    app.get("/t/studio/c/does-not-exist/view")
        .acting_as(&member().await)
        .await
        .assert_not_found();
}

#[laravel::test]
async fn the_engine_page_carries_the_payload(app: Application) -> laravel::Result<()> {
    let published = publish(standup()).await;
    canvases::ask(&published.canvas, 1, "/frames/5/body/0/items/0", "when?", None).await?;

    let response = app
        .get("/t/studio/c/2026-12-01-standup/view?v=1&embed=1")
        .acting_as(&member().await)
        .await;
    let payload = engine_payload(&response.assert_ok().assert_see("<title>Stand-up 01/12</title>").text());

    assert_eq!(payload["slug"], "2026-12-01-standup");
    assert_eq!(payload["version"], 1);
    assert_eq!(payload["latest"], 1);
    assert_eq!(payload["embed"], true);
    assert_eq!(payload["document"], standup());
    assert_eq!(payload["transcript"], json!(null));
    assert_eq!(payload["badges"], json!({ "/frames/5/body/0/items/0": 1 }));

    let standalone = app
        .get("/t/studio/c/2026-12-01-standup/view")
        .acting_as(&member().await)
        .await;
    assert_eq!(engine_payload(&standalone.text())["embed"], false);

    Ok(())
}

#[laravel::test]
async fn a_closing_script_tag_in_the_document_stays_inside_the_payload(app: Application) {
    let mut document = standup();
    document["frames"][0]["body"][1]["text"] = json!("</script><script>alert(1)</script>");
    publish(document).await;

    let response = app
        .get("/t/studio/c/2026-12-01-standup/view")
        .acting_as(&member().await)
        .await;
    let html = response.text();

    assert!(!html.contains("<script>alert(1)"));
    assert_eq!(
        engine_payload(&html)["document"]["frames"][0]["body"][1]["text"],
        "</script><script>alert(1)</script>"
    );
}

#[laravel::test(app = app_without_build)]
async fn exporting_without_a_frontend_build_explains_itself(app: Application) {
    publish(standup()).await;

    app.get("/t/studio/c/2026-12-01-standup/export")
        .acting_as(&member().await)
        .await
        .assert_status(503)
        .assert_see("npm run build");
}

#[laravel::test(app = app_with_build)]
async fn the_export_inlines_the_built_engine(app: Application) {
    publish(standup()).await;
    let mut second = standup();
    second["meta"]["title"] = json!("Stand-up revised");
    publish(second).await;

    let response = app
        .get("/t/studio/c/2026-12-01-standup/export?v=1")
        .acting_as(&member().await)
        .await;
    let html = response.assert_ok().text();
    let payload = engine_payload(&html);

    assert!(html.contains("<style>body { background: #f3efe6; }</style>"));
    assert!(html.contains(r#"<script type="module">console.log("<\/script>");</script>"#));
    assert!(!html.contains("/build/assets/"));
    assert!(html.contains("window.ocTheme"));
    assert_eq!(payload["version"], 1);
    assert_eq!(payload["latest"], 1);
    assert_eq!(payload["embed"], false);
    assert_eq!(payload["badges"], json!({}));
    assert_eq!(payload["document"]["meta"]["title"], "Stand-up 01/12");
}

#[laravel::test(app = app_with_build)]
async fn an_export_opens_in_the_asked_language(app: Application) {
    let mut document = standup();
    document["translations"] = json!({ "en": { "/meta/title": "Stand-up of 12/01" } });
    publish(document).await;

    let english = app
        .get("/t/studio/c/2026-12-01-standup/export?lang=en")
        .acting_as(&member().await)
        .await;
    let unknown = app
        .get("/t/studio/c/2026-12-01-standup/export?lang=english")
        .acting_as(&member().await)
        .await;

    assert_eq!(engine_payload(&english.assert_ok().text())["lang"], "en");
    assert!(engine_payload(&unknown.assert_ok().text()).get("lang").is_none());
}

#[laravel::test]
async fn a_viewer_link_with_a_language_passes_it_to_the_engine(app: Application) {
    publish(standup()).await;

    app.get("/t/studio/c/2026-12-01-standup?lang=en")
        .acting_as(&member().await)
        .await
        .assert_inertia()
        .equals("view_url", "/t/studio/c/2026-12-01-standup/view?v=1&embed=1&lang=en");
}

#[laravel::test(app = app_with_thumbnails)]
async fn the_thumbnail_is_served_only_from_the_thumbs_folder(app: Application) -> laravel::Result<()> {
    let mut canvas: Canvas = publish(standup()).await.canvas;

    app.get("/t/studio/c/2026-12-01-standup/thumb.png")
        .acting_as(&member().await)
        .await
        .assert_not_found();

    let thumbnail = canvas.thumbnail_path();
    update!(canvas { thumb_path: thumbnail }).await?;
    app.get("/t/studio/c/2026-12-01-standup/thumb.png")
        .acting_as(&member().await)
        .await
        .assert_ok()
        .assert_header("content-type", "image/png");
    app.get("/t/studio")
        .acting_as(&member().await)
        .await
        .assert_inertia()
        .equals("canvases.0.thumb_url", "/t/studio/c/2026-12-01-standup/thumb.png?v=1");

    update!(canvas {
        thumb_path: "storage/app/thumbs/../secret.png"
    })
    .await?;
    app.get("/t/studio/c/2026-12-01-standup/thumb.png")
        .acting_as(&member().await)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test(app = app_with_thumbnails)]
async fn the_dark_thumbnail_is_offered_only_when_it_exists(app: Application) -> laravel::Result<()> {
    let mut canvas: Canvas = publish(standup()).await.canvas;
    let light = canvas.thumbnail_path();
    update!(canvas { thumb_path: light }).await?;

    app.get("/t/studio")
        .acting_as(&member().await)
        .await
        .assert_inertia()
        .equals("canvases.0.thumb_dark_url", json!(null));
    app.get("/t/studio/c/2026-12-01-standup/thumb.png?theme=dark")
        .acting_as(&member().await)
        .await
        .assert_not_found();

    let dark = canvas.dark_thumbnail_path();
    update!(canvas { thumb_dark_path: dark }).await?;
    app.get("/t/studio")
        .acting_as(&member().await)
        .await
        .assert_inertia()
        .equals(
            "canvases.0.thumb_dark_url",
            "/t/studio/c/2026-12-01-standup/thumb.png?v=1&theme=dark",
        );
    app.get("/t/studio/c/2026-12-01-standup/thumb.png?theme=dark")
        .acting_as(&member().await)
        .await
        .assert_ok()
        .assert_header("content-type", "image/png");

    Ok(())
}

#[laravel::test]
async fn path_traversal_never_reads_files(app: Application) {
    publish(standup()).await;

    app.get("/t/studio/c/..%2F..%2F.env/thumb.png")
        .acting_as(&member().await)
        .await
        .assert_not_found();
    app.get("/t/studio/c/..%2F..%2F.env/view")
        .acting_as(&member().await)
        .await
        .assert_not_found();
    app.get("/t/studio/c/2026-12-01-standup/..%2F..%2F.env")
        .acting_as(&member().await)
        .await
        .assert_not_found();
}

#[laravel::test]
async fn deleting_a_canvas_takes_its_versions_and_questions_along(app: Application) -> laravel::Result<()> {
    let published = publish(standup()).await;
    canvases::ask(&published.canvas, 1, "/frames/0", "so?", None).await?;

    Canvas::find_or_fail(published.canvas.id).await?.delete().await?;

    app.assert_database_empty("canvas_versions").await;
    app.assert_database_empty("questions").await;
    assert_eq!(Question::query().count().await?, 0);

    Ok(())
}
