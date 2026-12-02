mod common;

use app::actions::canvases::{self, Draft, validate};
use app::actions::images::{self, UploadError};
use app::config::waifuvault::Waifuvault;
use app::models::{Author, Canvas, CanvasVersion, Image};
use common::{fixture_path, member, png, publish, standup, temporary_base_path};
use laravel::http::Method;
use laravel::http::client::{self, Attachment, HttpFake};
use laravel::testing::prelude::*;
use serde_json::Value;

const VAULT: &str = "https://waifuvault.test/rest/test-bucket";
const HOSTED_URL: &str = "https://waifuvault.moe/f/abc/login.png";
const FIRST_BOARD: &str = "/frames/1/body/1";
const SECOND_BOARD: &str = "/frames/3/body/1";

fn vault() -> HttpFake {
    client::fake()
        .with(
            "waifuvault.test/*",
            json!({ "token": "tok-123", "url": HOSTED_URL, "retentionPeriod": "334 days" }),
        )
        .prevent_stray_requests()
}

fn board_image(caption: &str) -> Value {
    json!({ "src": "https://waifuvault.moe/f/x/old.png", "width": 10, "height": 10, "caption": caption })
}

/// The stand-up with an image board in "quinta" and another in "mensagem".
fn with_two_boards() -> Value {
    let mut document = standup();
    for (frame, caption) in [(1, "first"), (3, "second")] {
        document["frames"][frame]["body"]
            .as_array_mut()
            .unwrap()
            .push(json!({ "type": "imageboard", "items": [board_image(caption)] }));
    }

    document
}

async fn uploaded_image() -> Image {
    images::upload(&common::studio().await, png(3, 2, 200), "login.png", Author::Me)
        .await
        .expect("the image uploads")
        .image
}

async fn latest(canvas: &Canvas) -> CanvasVersion {
    Canvas::first_where(Canvas::slug.eq(&canvas.slug))
        .await
        .unwrap()
        .expect("the canvas exists")
        .find_version(None)
        .await
        .unwrap()
        .expect("the canvas has a version")
}

#[laravel::test]
async fn an_upload_puts_the_file_once_and_reuses_it_after(app: Application) -> laravel::Result<()> {
    let http = vault();

    let first = images::upload(&common::studio().await, png(3, 2, 200), "login.png", Author::Agent)
        .await
        .unwrap();
    let again = images::upload(&common::studio().await, png(3, 2, 200), "other-name.png", Author::Me)
        .await
        .unwrap();

    assert!(!first.reused);
    assert!(again.reused);
    assert_eq!(again.image.id, first.image.id);
    assert_eq!(first.image.url, HOSTED_URL);
    assert_eq!(first.image.token.as_deref(), Some("tok-123"));
    assert_eq!((first.image.width, first.image.height), (3, 2));
    assert_eq!(first.image.mime, "image/png");
    assert_eq!(first.image.filename, "login.png");
    assert_eq!(first.image.uploaded_by, Author::Agent);
    assert_eq!(first.image.sha256.len(), 64);
    assert!(first.image.sha256.bytes().all(|byte| byte.is_ascii_hexdigit()));

    http.assert_sent_count(1);
    http.assert_sent(|request| {
        request.method() == Method::PUT && request.url() == VAULT && request.has_file("file", "login.png")
    });
    app.assert_database_count("images", 1).await;

    Ok(())
}

#[laravel::test]
async fn the_upload_address_has_the_bucket_only_when_there_is_one() {
    let address = |bucket: Option<&str>| {
        Waifuvault {
            url: "https://waifuvault.moe/rest/".to_owned(),
            bucket_id: bucket.map(str::to_owned),
        }
        .upload_url(None)
    };

    assert_eq!(address(None), "https://waifuvault.moe/rest");
    assert_eq!(address(Some(" ")), "https://waifuvault.moe/rest");
    assert_eq!(address(Some("abc")), "https://waifuvault.moe/rest/abc");
}

#[laravel::test]
async fn files_that_are_not_png_jpeg_gif_or_webp_are_refused(app: Application) {
    let http = vault();
    let bitmap = [b"BM".as_slice(), &[0; 60]].concat();

    for bytes in [b"this is not an image".to_vec(), bitmap, Vec::new()] {
        let error = images::upload(&common::studio().await, bytes, "fake.png", Author::Me)
            .await
            .unwrap_err();
        assert!(matches!(error, UploadError::Refused(_)), "{error:?}");
    }

    http.assert_nothing_sent();
    app.assert_database_empty("images").await;
}

#[laravel::test]
async fn the_type_and_size_come_from_the_bytes(_app: Application) {
    let _http = vault();
    let mut gif = b"GIF89a".to_vec();
    gif.extend(640u16.to_le_bytes());
    gif.extend(480u16.to_le_bytes());
    gif.extend([0; 16]);

    let image = images::upload(&common::studio().await, gif, "capture.png", Author::Me)
        .await
        .unwrap()
        .image;

    assert_eq!(image.mime, "image/gif");
    assert_eq!((image.width, image.height), (640, 480));
}

#[laravel::test]
async fn a_vault_error_becomes_a_readable_reason(app: Application) {
    let _http = client::fake()
        .with(
            "waifuvault.test/*",
            client::response().status(503).body("under maintenance"),
        )
        .prevent_stray_requests();

    let error = images::upload(&common::studio().await, png(2, 2, 10), "a.png", Author::Me)
        .await
        .unwrap_err();

    assert!(matches!(error, UploadError::Vault(_)), "{error:?}");
    assert_eq!(error.to_string(), "WaifuVault answered 503: under maintenance");
    app.assert_database_empty("images").await;
}

#[laravel::test]
async fn an_unreachable_vault_says_so(_app: Application) {
    let _http = client::fake()
        .with("waifuvault.test/*", client::failed_connection())
        .prevent_stray_requests();

    let error = images::upload(&common::studio().await, png(2, 2, 10), "a.png", Author::Me)
        .await
        .unwrap_err();

    assert_eq!(error.to_string(), "could not reach WaifuVault");
}

#[laravel::test]
async fn attaching_to_a_targeted_image_board_appends_the_item(_app: Application) -> laravel::Result<()> {
    let _http = vault();
    let published = publish(with_two_boards()).await;
    let image = uploaded_image().await;
    let item = images::board_item(&image, "  Login **breaks** with an empty password ", None);

    let attached = images::attach(&published.canvas, &published.version, item, Some(SECOND_BOARD))
        .await
        .unwrap();

    let version = attached.version;
    assert_eq!(version.number, 2);
    assert_eq!(version.author, Author::Me);
    assert_eq!(
        version.note.as_deref(),
        Some("image: Login breaks with an empty password")
    );
    assert_eq!(version.changes.changed, vec!["mensagem".to_owned()]);
    let items = version.document.pointer(&format!("{SECOND_BOARD}/items")).unwrap();
    assert_eq!(
        items[1],
        json!({ "src": HOSTED_URL, "width": 3, "height": 2, "caption": "Login **breaks** with an empty password" })
    );
    assert_eq!(attached.canvas.current_version, 2);

    Ok(())
}

#[laravel::test]
async fn a_target_that_moved_away_falls_back_to_the_first_image_board(_app: Application) -> laravel::Result<()> {
    let _http = vault();
    let published = publish(with_two_boards()).await;
    let mut reordered = with_two_boards();
    reordered["frames"].as_array_mut().unwrap().swap(3, 4);
    publish(reordered).await;
    let item = images::board_item(&uploaded_image().await, "screen", None);

    let attached = images::attach(&published.canvas, &published.version, item, Some(SECOND_BOARD))
        .await
        .unwrap();

    let document = &attached.version.document;
    assert_eq!(attached.version.number, 3);
    assert_eq!(
        document
            .pointer(&format!("{FIRST_BOARD}/items"))
            .unwrap()
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(
        document
            .pointer("/frames/4/body/1/items")
            .unwrap()
            .as_array()
            .unwrap()
            .len(),
        1
    );

    Ok(())
}

#[laravel::test]
async fn without_a_target_the_first_image_board_gets_the_image(_app: Application) -> laravel::Result<()> {
    let _http = vault();
    let published = publish(with_two_boards()).await;
    let item = images::board_item(&uploaded_image().await, "screen", None);

    let attached = images::attach(&published.canvas, &published.version, item, None)
        .await
        .unwrap();

    let items = attached
        .version
        .document
        .pointer(&format!("{FIRST_BOARD}/items"))
        .unwrap();
    assert_eq!(items.as_array().unwrap().len(), 2);
    assert_eq!(items[1]["caption"], "screen");

    Ok(())
}

#[laravel::test]
async fn without_an_image_board_a_new_frame_holds_the_image(_app: Application) -> laravel::Result<()> {
    let _http = vault();
    let mut document = standup();
    document["frames"][2]["id"] = json!("images");
    document["layout"]["rows"][0][2] = json!("images");
    document["links"][0]["from"] = json!("images");
    let published = publish(document).await;
    let item = images::board_item(&uploaded_image().await, "screen", None);

    let attached = images::attach(&published.canvas, &published.version, item.clone(), None)
        .await
        .unwrap();

    let document = &attached.version.document;
    assert_eq!(
        document["frames"][6],
        json!({ "id": "images-2", "title": "Images", "body": [{ "type": "imageboard", "items": [item] }] })
    );
    assert_eq!(document["layout"]["rows"][2], json!(["images-2"]));
    assert_eq!(attached.version.changes.added, vec!["images-2".to_owned()]);

    Ok(())
}

#[laravel::test]
async fn a_canvas_without_rows_gets_the_frame_without_touching_the_layout(_app: Application) -> laravel::Result<()> {
    let _http = vault();
    let mut document = standup();
    document["layout"].as_object_mut().unwrap().remove("rows");
    let published = publish(document).await;
    let item = images::board_item(&uploaded_image().await, "screen", None);

    let attached = images::attach(&published.canvas, &published.version, item, None)
        .await
        .unwrap();

    let document = &attached.version.document;
    assert_eq!(document["frames"][6]["id"], "images");
    assert!(document["layout"].get("rows").is_none());

    Ok(())
}

#[laravel::test]
async fn attaching_keeps_the_stored_transcript(_app: Application) -> laravel::Result<()> {
    let _http = vault();
    let canvas = std::fs::read(fixture_path("standup-transcript/canvas.json")).unwrap();
    let transcript = std::fs::read(fixture_path("standup-transcript/sources/transcript.txt")).unwrap();
    let folder = temporary_base_path(
        "images-transcript",
        &[("canvas.json", &canvas), ("sources/transcript.txt", &transcript)],
    );
    let draft = Draft::from_file(folder.join("canvas.json")).await.unwrap();
    let published = canvases::publish(&common::studio().await, &draft, None, Author::Agent)
        .await
        .unwrap();
    let item = images::board_item(&uploaded_image().await, "screen", None);

    let attached = images::attach(&published.canvas, &published.version, item, None)
        .await
        .unwrap();

    assert!(published.version.transcript.is_some());
    assert_eq!(attached.version.transcript, published.version.transcript);
    assert!(attached.canvas.has_transcript);

    Ok(())
}

#[laravel::test]
async fn the_viewer_uploads_an_image_pointing_at_a_frame(app: Application) -> laravel::Result<()> {
    let http = vault();
    publish(with_two_boards()).await;

    app.post("/t/studio/c/2026-12-01-standup/images")
        .acting_as(&member().await)
        .from("/t/studio/c/2026-12-01-standup")
        .attach("file", Attachment::from_data(png(4, 3, 90), "login.png"))
        .form([
            ("caption", "Broken login"),
            ("version", "1"),
            ("target", SECOND_BOARD),
            ("points_to_anchor", "/frames/4"),
            ("points_to_label", "riscos"),
        ])
        .await
        .assert_redirect_to("/t/studio/c/2026-12-01-standup")
        .assert_session_has("status", "image added");

    let canvas = Canvas::first_where(Canvas::slug.eq("2026-12-01-standup"))
        .await?
        .unwrap();
    let version = latest(&canvas).await;
    assert_eq!(version.number, 2);
    assert_eq!(version.author, Author::Me);
    assert_eq!(
        version.document.pointer(&format!("{SECOND_BOARD}/items/1")).unwrap(),
        &json!({
            "src": HOSTED_URL,
            "width": 4,
            "height": 3,
            "caption": "Broken login",
            "points_to": { "anchor": "/frames/4", "label": "riscos" },
        })
    );
    app.assert_database_has("images", json!({ "uploaded_by": "me", "width": 4, "height": 3 }))
        .await;
    http.assert_sent_count(1);

    Ok(())
}

#[laravel::test]
async fn the_viewer_may_point_at_a_url(app: Application) -> laravel::Result<()> {
    let _http = vault();
    publish(standup()).await;

    app.post("/t/studio/c/2026-12-01-standup/images")
        .acting_as(&member().await)
        .from("/t/studio/c/2026-12-01-standup")
        .attach("file", Attachment::fake_image("screen.png", 8, 6))
        .form([
            ("caption", "Checkout with Pix"),
            ("version", "1"),
            ("points_to_url", "https://github.com/acme/app/pull/42"),
        ])
        .await
        .assert_redirect_to("/t/studio/c/2026-12-01-standup");

    let canvas = Canvas::first_where(Canvas::slug.eq("2026-12-01-standup"))
        .await?
        .unwrap();
    let document = latest(&canvas).await.document;
    assert_eq!(document["frames"][6]["id"], "images");
    assert_eq!(
        document["frames"][6]["body"][0]["items"][0]["points_to"],
        json!({ "url": "https://github.com/acme/app/pull/42" })
    );

    Ok(())
}

#[laravel::test]
async fn the_upload_form_refuses_bad_input_without_calling_the_vault(app: Application) {
    let http = vault();
    publish(standup()).await;
    let member = member().await;
    let post = || {
        app.post("/t/studio/c/2026-12-01-standup/images")
            .acting_as(&member)
            .from("/t/studio/c/2026-12-01-standup")
            .header("accept", "application/json")
    };

    post()
        .attach("file", Attachment::from_data(b"text".to_vec(), "note.png"))
        .form([("caption", "x"), ("version", "1")])
        .await
        .assert_invalid(&["file"]);

    post()
        .attach("file", Attachment::from_data(png(2, 2, 1), "a.png"))
        .form([("caption", ""), ("version", "1")])
        .await
        .assert_invalid(&["caption"]);

    post()
        .attach("file", Attachment::from_data(png(2, 2, 1), "a.png"))
        .form([("caption", "x"), ("version", "9")])
        .await
        .assert_invalid(&["version"]);

    post()
        .attach("file", Attachment::from_data(png(2, 2, 1), "a.png"))
        .form([
            ("caption", "x"),
            ("version", "1"),
            ("points_to_url", "https://example.com"),
            ("points_to_anchor", "/frames/1"),
        ])
        .await
        .assert_invalid(&["points_to_url"]);

    post()
        .attach("file", Attachment::from_data(png(2, 2, 1), "a.png"))
        .form([("caption", "x"), ("version", "1"), ("points_to_anchor", "/frames/40")])
        .await
        .assert_invalid_messages(&[("points_to_anchor", "does not point to any item of v1")]);

    post()
        .attach("file", Attachment::from_data(png(2, 2, 1), "a.png"))
        .form([
            ("caption", "x"),
            ("version", "1"),
            ("points_to_url", "ftp://example.com"),
        ])
        .await
        .assert_invalid(&["points_to_url"]);

    http.assert_nothing_sent();
    app.assert_database_empty("images").await;
    app.assert_database_count("canvas_versions", 1).await;
}

#[laravel::test]
async fn a_vault_failure_shows_on_the_file_field(app: Application) {
    let _http = client::fake()
        .with("waifuvault.test/*", client::response().status(502).body("bad gateway"))
        .prevent_stray_requests();
    publish(standup()).await;

    app.post("/t/studio/c/2026-12-01-standup/images")
        .acting_as(&member().await)
        .header("accept", "application/json")
        .attach("file", Attachment::from_data(png(2, 2, 1), "a.png"))
        .form([("caption", "x"), ("version", "1")])
        .await
        .assert_invalid_messages(&[("file", "WaifuVault answered 502: bad gateway")]);

    app.assert_database_count("canvas_versions", 1).await;
}

/// Calls an MCP tool and returns the JSON in its text content, and whether it is an error.
async fn call(app: &Application, tool: &str, arguments: Value) -> (Value, bool) {
    let response = app
        .post(common::mcp_endpoint().await)
        .json(json!({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "tools/call",
            "params": { "name": tool, "arguments": arguments },
        }))
        .await;
    response.assert_ok();

    let result = response.json()["result"].clone();
    let text = result["content"][0]["text"]
        .as_str()
        .expect("the tool answers with text");

    (serde_json::from_str(text).unwrap(), result["isError"] == json!(true))
}

#[laravel::test]
async fn the_agent_uploads_through_the_mcp_and_reuses_the_same_file(app: Application) {
    let http = vault();
    let folder = temporary_base_path("mcp-upload", &[("login.png", &png(5, 4, 33))]);
    let path = folder.join("login.png").display().to_string();

    let (first, is_error) = call(&app, "canvas_upload_image", json!({ "path": path })).await;
    assert!(!is_error, "{first}");
    assert_eq!(first["url"], HOSTED_URL);
    assert_eq!(first["width"], 5);
    assert_eq!(first["height"], 4);
    assert_eq!(first["reused"], false);
    assert_eq!(first["sha256"].as_str().unwrap().len(), 64);

    let (again, _) = call(&app, "canvas_upload_image", json!({ "path": path })).await;
    assert_eq!(again["reused"], true);
    assert_eq!(again["sha256"], first["sha256"]);

    http.assert_sent_count(1);
    app.assert_database_has("images", json!({ "uploaded_by": "agent" }))
        .await;
    app.assert_database_empty("canvases").await;
}

#[laravel::test]
async fn the_mcp_upload_refuses_a_missing_file(app: Application) {
    let http = vault();

    let (missing, is_error) = call(
        &app,
        "canvas_upload_image",
        json!({ "path": "/tmp/does/not/exist.png" }),
    )
    .await;
    assert!(is_error);
    assert_eq!(missing["error"], "file does not exist: /tmp/does/not/exist.png");

    let (relative, is_error) = call(&app, "canvas_upload_image", json!({ "path": "x.png" })).await;
    assert!(is_error);
    assert_eq!(relative["error"], "path must be an absolute path: x.png");

    let text = temporary_base_path("mcp-upload-text", &[("note.png", b"nothing")]).join("note.png");
    let (refused, is_error) = call(&app, "canvas_upload_image", json!({ "path": text })).await;
    assert!(is_error);
    assert_eq!(refused["error"], "the file is not a png, jpeg, gif or webp image");

    http.assert_nothing_sent();
}

#[laravel::test]
async fn the_tool_list_has_the_upload(app: Application) {
    let response = app
        .post(common::mcp_endpoint().await)
        .json(json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" }))
        .await;

    let tools = response.json()["result"]["tools"].clone();
    let upload = tools
        .as_array()
        .unwrap()
        .iter()
        .find(|tool| tool["name"] == "canvas_upload_image")
        .expect("the upload tool is listed");
    assert_eq!(upload["inputSchema"]["required"], json!([]));
    assert!(upload["inputSchema"]["properties"]["data"].is_object());
}

#[laravel::test]
async fn points_to_needs_one_target_that_exists(_app: Application) {
    let mut document = with_two_boards();
    let items = document
        .pointer_mut(&format!("{FIRST_BOARD}/items"))
        .unwrap()
        .as_array_mut()
        .unwrap();
    items[0]["points_to"] = json!({ "frame": "does-not-exist" });
    items.push(json!({ "src": "https://x.test/a.png", "caption": "a", "points_to": { "frame": "riscos", "url": "https://x.test" } }));
    items.push(json!({ "src": "https://x.test/b.png", "caption": "b", "points_to": { "anchor": "/frames/4/body/9" } }));
    items.push(json!({ "src": "https://x.test/c.png", "caption": "c", "points_to": { "label": "label only" } }));
    items.push(
        json!({ "src": "https://x.test/d.png", "caption": "d", "points_to": { "anchor": "/frames/4/body/0/items/0" } }),
    );

    let errors = validate(&Draft::new(document.clone())).await.errors;

    assert_eq!(
        errors,
        vec![
            "$.frames[1].body[1].items[0].points_to.frame: frame \"does-not-exist\" does not exist",
            "$.frames[1].body[1].items[1].points_to: use exactly one of frame, anchor and url",
            "$.frames[1].body[1].items[2].points_to.anchor: \"/frames/4/body/9\" does not point to any item",
            "$.frames[1].body[1].items[3].points_to: use exactly one of frame, anchor and url",
        ]
    );
    let refused = canvases::publish(&common::studio().await, &Draft::new(document), None, Author::Agent).await;
    assert!(refused.is_err());
}

#[laravel::test]
async fn an_image_without_size_is_a_warning() {
    let mut document = with_two_boards();
    document["frames"][3]["body"][1]["items"][0]
        .as_object_mut()
        .unwrap()
        .remove("height");
    document["frames"][1]["body"][1]["items"][0]["points_to"] = json!({ "frame": "riscos" });

    let validation = validate(&Draft::new(document)).await;

    assert_eq!(validation.errors, Vec::<String>::new());
    assert_eq!(
        validation.warnings,
        vec!["$.frames[3].body[1].items[0]: image without width/height: the layout can shift"]
    );
}

#[laravel::test]
async fn the_chart_and_imageboard_examples_are_valid() {
    let schema = app::support::canvas::schema();
    for block in ["chart", "imageboard"] {
        let examples = schema["$defs"][format!("block.{block}")]["examples"]
            .as_array()
            .unwrap();
        for example in examples {
            let mut document = standup();
            document["frames"][4]["body"] = json!([example]);

            let validation = validate(&Draft::new(document)).await;

            assert_eq!(validation.errors, Vec::<String>::new(), "{block}: {example}");
        }
    }
}

#[laravel::test]
async fn chart_series_accept_nulls_and_points_but_not_text() {
    let mut document = standup();
    document["frames"][4]["body"] = json!([{
        "type": "chart",
        "chart": "line",
        "series": [
            { "name": "a", "data": [1, null, 2.5] },
            { "name": "b", "data": [{ "x": "seg", "y": null }, { "x": 2, "y": [1, 2] }] },
        ],
    }]);
    assert_eq!(
        validate(&Draft::new(document.clone())).await.errors,
        Vec::<String>::new()
    );

    document["frames"][4]["body"][0]["series"][0]["data"][1] = json!("a lot");
    let errors = validate(&Draft::new(document)).await.errors;
    assert_eq!(
        errors,
        vec!["$.frames[4].body[0].series[0].data[1]: does not match any of the accepted shapes"]
    );
}
