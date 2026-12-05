mod common;

use app::actions::canvases;
use app::models::{Question, QuestionStatus, Reply};
use common::{THEME_VIEW, fixture_path, publish, standup, temporary_base_path};
use laravel::testing::prelude::*;
use serde_json::Value;

const ACTION_ANCHOR: &str = "/frames/5/body/0/items/2";

/// Calls a tool and returns the JSON in its text content, and whether it came back as an error.
async fn call(app: &Application, tool: &str, arguments: Value) -> (Value, bool) {
    let response = app
        .post(common::mcp_endpoint().await)
        .json(json!({
            "jsonrpc": "2.0",
            "id": 7,
            "method": "tools/call",
            "params": { "name": tool, "arguments": arguments },
        }))
        .await;
    response.assert_ok();

    let body = response.json();
    let result = &body["result"];
    let text = result["content"][0]["text"]
        .as_str()
        .expect("the tool answers with text");
    assert_eq!(result["content"][0]["type"], "text");

    (
        serde_json::from_str(text).expect("the text is JSON"),
        result["isError"] == json!(true),
    )
}

fn transcript_draft(folder: &str) -> std::path::PathBuf {
    let canvas = std::fs::read(fixture_path("standup-transcript/canvas.json")).unwrap();
    let transcript = std::fs::read(fixture_path("standup-transcript/sources/transcript.txt")).unwrap();

    temporary_base_path(
        folder,
        &[("canvas.json", &canvas), ("sources/transcript.txt", &transcript)],
    )
    .join("canvas.json")
}

#[laravel::test]
async fn the_handshake_names_the_server_and_its_tools(app: Application) {
    app.post(common::mcp_endpoint().await)
        .json(json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": { "protocolVersion": "2025-03-26", "capabilities": {}, "clientInfo": { "name": "test", "version": "1" } },
        }))
        .await
        .assert_ok()
        .assert_json(json!({
            "jsonrpc": "2.0",
            "id": 1,
            "result": {
                "protocolVersion": "2025-03-26",
                "capabilities": { "tools": {} },
                "serverInfo": { "name": "overthinking-canvas" },
            },
        }));
}

#[laravel::test]
async fn an_unknown_protocol_version_gets_the_newest_one(app: Application) {
    app.post(common::mcp_endpoint().await)
        .json(
            json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": { "protocolVersion": "1999-01-01" } }),
        )
        .await
        .assert_ok()
        .assert_json_path("result.protocolVersion", "2025-06-18");
}

#[laravel::test]
async fn a_notification_is_accepted_without_a_body(app: Application) {
    let response = app
        .post(common::mcp_endpoint().await)
        .json(json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }))
        .await;

    response.assert_status(202);
    assert!(response.text().is_empty());
}

#[laravel::test]
async fn ping_answers_an_empty_result(app: Application) {
    app.post(common::mcp_endpoint().await)
        .json(json!({ "jsonrpc": "2.0", "id": "a", "method": "ping" }))
        .await
        .assert_ok()
        .assert_json(json!({ "id": "a", "result": {} }));
}

#[laravel::test]
async fn every_tool_is_listed_with_its_input_schema(app: Application) {
    let response = app
        .post(common::mcp_endpoint().await)
        .json(json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" }))
        .await;
    response.assert_ok();

    let body = response.json();
    let tools = body["result"]["tools"].as_array().expect("a list of tools");
    let names: Vec<&str> = tools.iter().map(|tool| tool["name"].as_str().unwrap()).collect();
    assert_eq!(
        names,
        [
            "canvas_catalog",
            "canvas_validate",
            "canvas_publish",
            "canvas_lab_append",
            "canvas_list",
            "canvas_get",
            "canvas_questions",
            "canvas_answer",
            "canvas_check",
            "canvas_export",
            "canvas_upload_image",
            "spec_check",
            "spec_doubts",
            "spec_answer",
            "spec_scope",
        ]
    );
    assert!(tools.iter().all(|tool| tool["inputSchema"]["type"] == "object"));
}

#[laravel::test]
async fn an_unknown_method_is_a_json_rpc_error(app: Application) {
    app.post(common::mcp_endpoint().await)
        .json(json!({ "jsonrpc": "2.0", "id": 3, "method": "resources/list" }))
        .await
        .assert_ok()
        .assert_json(json!({ "id": 3, "error": { "code": -32601 } }));
}

#[laravel::test]
async fn an_unknown_tool_is_a_json_rpc_error(app: Application) {
    app.post(common::mcp_endpoint().await)
        .json(json!({ "jsonrpc": "2.0", "id": 4, "method": "tools/call", "params": { "name": "canvas_banana" } }))
        .await
        .assert_ok()
        .assert_json(json!({ "id": 4, "error": { "code": -32602 } }));
}

#[laravel::test]
async fn a_body_that_is_not_json_is_a_parse_error(app: Application) {
    app.post(common::mcp_endpoint().await)
        .header("content-type", "application/json")
        .body(r#"{"jsonrpc":"#)
        .await
        .assert_status(400)
        .assert_json(json!({ "id": null, "error": { "code": -32700 } }));
}

#[laravel::test]
async fn get_and_delete_are_not_allowed(app: Application) {
    app.get("/api/mcp").await.assert_status(405);
    app.delete("/api/mcp").await.assert_status(405);
}

#[laravel::test]
async fn a_foreign_origin_is_forbidden(app: Application) {
    app.post(common::mcp_endpoint().await)
        .header("origin", "https://evil.example")
        .json(json!({ "jsonrpc": "2.0", "id": 5, "method": "ping" }))
        .await
        .assert_status(403);
}

#[laravel::test]
async fn the_servers_own_origin_is_allowed(app: Application) {
    for origin in ["http://127.0.0.1:8090", "http://localhost:8090"] {
        app.post(common::mcp_endpoint().await)
            .header("origin", origin)
            .json(json!({ "jsonrpc": "2.0", "id": 6, "method": "ping" }))
            .await
            .assert_ok();
    }
}

#[laravel::test]
async fn publishing_from_a_path_creates_the_first_version(app: Application) -> laravel::Result<()> {
    let path = transcript_draft("mcp-publish-from-path");

    let (result, is_error) = call(
        &app,
        "canvas_publish",
        json!({ "path": path.to_string_lossy(), "note": "first" }),
    )
    .await;

    assert!(!is_error, "{result}");
    assert_eq!(result["slug"], "2026-12-01-standup-transcript");
    assert_eq!(result["version"], 1);
    assert_eq!(
        result["url"],
        "http://127.0.0.1:8090/t/studio/c/2026-12-01-standup-transcript"
    );
    assert_eq!(result["changes"]["added"][0], "abertura");
    app.assert_database_has(
        "canvas_versions",
        json!({ "number": 1, "note": "first", "author": "agent" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn an_invalid_document_comes_back_as_a_tool_error(app: Application) {
    let mut document = standup();
    document["frames"][0]["body"][0] = json!({ "type": "banana" });

    let (result, is_error) = call(&app, "canvas_publish", json!({ "document": document })).await;

    assert!(is_error);
    assert_eq!(result["ok"], false);
    assert!(
        result["errors"][0]
            .as_str()
            .unwrap()
            .contains("type \"banana\" unknown. Known:"),
        "{result}"
    );
    app.assert_database_empty("canvases").await;
}

#[laravel::test]
async fn a_missing_file_says_so(app: Application) {
    let (result, is_error) = call(
        &app,
        "canvas_validate",
        json!({ "path": "/tmp/does/not/exist/canvas.json" }),
    )
    .await;

    assert!(is_error);
    assert_eq!(result["error"], "file does not exist: /tmp/does/not/exist/canvas.json");
}

#[laravel::test]
async fn a_tool_without_its_arguments_explains_what_is_missing(app: Application) {
    let (result, is_error) = call(&app, "canvas_publish", json!({})).await;
    assert!(is_error);
    assert_eq!(
        result["error"],
        "send path (absolute path of the canvas.json) or document"
    );

    let (result, is_error) = call(&app, "canvas_get", json!({ "slug": "2026-12-01-nothing" })).await;
    assert!(is_error);
    assert_eq!(
        result["error"],
        "the canvas \"2026-12-01-nothing\" does not exist. See canvas_list."
    );
}

#[laravel::test]
async fn validating_writes_nothing(app: Application) {
    let (result, is_error) = call(&app, "canvas_validate", json!({ "document": standup() })).await;

    assert!(!is_error);
    assert_eq!(
        result,
        json!({ "ok": true, "slug": "2026-12-01-standup", "errors": [], "warnings": [] })
    );
    app.assert_database_empty("canvases").await;
}

#[laravel::test]
async fn a_slug_that_exists_warns_that_publishing_adds_a_version(app: Application) {
    publish(standup()).await;
    let warning = "the canvas 2026-12-01-standup already exists (v1, \"Stand-up 01/12\"); publishing creates v2";

    let (validated, _) = call(&app, "canvas_validate", json!({ "document": standup() })).await;
    assert_eq!(validated["warnings"], json!([warning]));

    let (published, is_error) = call(&app, "canvas_publish", json!({ "document": standup() })).await;
    assert!(!is_error);
    assert_eq!(published["version"], 2);
    assert_eq!(published["warnings"], json!([warning]));
}

#[laravel::test]
async fn listing_filters_by_text_kind_and_project(app: Application) {
    publish(standup()).await;
    let mut other = standup();
    other["meta"]["slug"] = json!("kickoff");
    other["meta"]["title"] = json!("Kickoff Acme");
    other["meta"]["kind"] = json!("kickoff");
    publish(other).await;

    let (all, _) = call(&app, "canvas_list", json!({})).await;
    assert_eq!(all.as_array().unwrap().len(), 2);

    let (found, _) = call(&app, "canvas_list", json!({ "query": "KICK" })).await;
    assert_eq!(found.as_array().unwrap().len(), 1);
    assert_eq!(found[0]["slug"], "2026-12-01-kickoff");
    assert_eq!(found[0]["url"], "http://127.0.0.1:8090/t/studio/c/2026-12-01-kickoff");

    let (meetings, _) = call(&app, "canvas_list", json!({ "kind": "meeting", "project": "acme" })).await;
    assert_eq!(meetings.as_array().unwrap().len(), 1);
    assert_eq!(meetings[0]["slug"], "2026-12-01-standup");
}

#[laravel::test]
async fn getting_a_version_writes_a_draft_with_the_redacted_transcript(app: Application) {
    let source = transcript_draft("mcp-get-source");
    call(&app, "canvas_publish", json!({ "path": source.to_string_lossy() })).await;
    let destination = temporary_base_path("mcp-get-destination", &[]);
    let _ = std::fs::remove_dir_all(destination.join("sources"));

    let (result, is_error) = call(
        &app,
        "canvas_get",
        json!({ "slug": "2026-12-01-standup-transcript", "write_to": destination.to_string_lossy() }),
    )
    .await;

    assert!(!is_error, "{result}");
    assert_eq!(result["version"], 1);
    assert_eq!(result["versions"][0]["number"], 1);
    assert!(result.get("document").is_none());
    let canvas_file = destination.join("canvas.json");
    let transcript_file = destination.join("sources/transcript.json");
    assert_eq!(result["written"]["canvas"], canvas_file.to_string_lossy().as_ref());
    assert_eq!(
        result["written"]["transcript"],
        transcript_file.to_string_lossy().as_ref()
    );

    let document: Value = serde_json::from_str(&std::fs::read_to_string(&canvas_file).unwrap()).unwrap();
    assert_eq!(
        document["sources"]["transcript"],
        json!({ "file": "sources/transcript.json", "format": "json" })
    );
    let transcript = std::fs::read_to_string(&transcript_file).unwrap();
    assert!(transcript.contains("[greetings and personal chat omitted]"));
    assert!(!transcript.contains("vitamin"));

    let (validated, _) = call(
        &app,
        "canvas_validate",
        json!({ "path": canvas_file.to_string_lossy() }),
    )
    .await;
    assert_eq!(validated["ok"], true, "{validated}");
}

#[laravel::test]
async fn getting_without_write_to_returns_the_document(app: Application) {
    publish(standup()).await;

    let (result, is_error) = call(
        &app,
        "canvas_get",
        json!({ "slug": "2026-12-01-standup", "version": 1 }),
    )
    .await;

    assert!(!is_error);
    assert_eq!(result["document"], standup());

    let (missing, is_error) = call(
        &app,
        "canvas_get",
        json!({ "slug": "2026-12-01-standup", "version": 4 }),
    )
    .await;
    assert!(is_error);
    assert_eq!(
        missing["error"],
        "v4 does not exist in 2026-12-01-standup (the latest is v1)"
    );
}

#[laravel::test]
async fn answering_a_question_marks_it_answered(app: Application) -> laravel::Result<()> {
    let published = publish(standup()).await;
    let question = canvases::ask(&published.canvas, 1, ACTION_ANCHOR, "why does it have no owner?", None).await?;

    let (open, _) = call(&app, "canvas_questions", json!({})).await;
    assert_eq!(open.as_array().unwrap().len(), 1);
    assert_eq!(open[0]["id"], question.id);
    assert_eq!(open[0]["slug"], "2026-12-01-standup");
    assert_eq!(open[0]["canvas_title"], "Stand-up 01/12");
    assert_eq!(open[0]["anchor"], ACTION_ANCHOR);
    assert_eq!(open[0]["frame_id"], "acoes");
    assert_eq!(open[0]["label"], "Merge plan of the story branch");
    assert_eq!(open[0]["item"], standup()["frames"][5]["body"][0]["items"][2]);
    assert_eq!(open[0]["located_in_latest"], true);
    assert_eq!(open[0]["latest_version"], 1);
    assert_eq!(
        open[0]["url"],
        format!(
            "http://127.0.0.1:8090/t/studio/c/2026-12-01-standup?v=1&q={}",
            question.id
        )
    );
    assert!(open[0]["frame_title"].as_str().is_some_and(|title| !title.is_empty()));

    let (answered, is_error) = call(
        &app,
        "canvas_answer",
        json!({ "question_id": question.id, "body": "Nobody took it in the stand-up.", "version": 1 }),
    )
    .await;
    assert!(!is_error, "{answered}");
    assert_eq!(answered["status"], "answered");
    assert_eq!(answered["reply"]["author"], "agent");

    let question = Question::find_or_fail(question.id).await?;
    assert_eq!(question.status, QuestionStatus::Answered);
    let reply = Reply::first_where(Reply::question_id.eq(question.id))
        .await?
        .expect("the reply is stored");
    assert_eq!(reply.body, "Nobody took it in the stand-up.");
    assert_eq!(reply.version_number, Some(1));

    let (still_open, _) = call(&app, "canvas_questions", json!({ "slug": "2026-12-01-standup" })).await;
    assert_eq!(still_open, json!([]));
    let (answered_list, _) = call(&app, "canvas_questions", json!({ "status": "answered" })).await;
    assert_eq!(
        answered_list[0]["replies"][0]["body"],
        "Nobody took it in the stand-up."
    );

    Ok(())
}

#[laravel::test]
async fn an_answer_to_a_missing_question_or_with_an_empty_body_is_refused(app: Application) -> laravel::Result<()> {
    let canvas = publish(standup()).await.canvas;
    let question = Question::factory().for_(Question::canvas, &canvas).create().await?;

    let (missing, is_error) = call(
        &app,
        "canvas_answer",
        json!({ "question_id": question.id + 1000, "body": "hi" }),
    )
    .await;
    assert!(is_error);
    assert!(missing["error"].as_str().unwrap().contains("does not exist"));

    let (empty, is_error) = call(
        &app,
        "canvas_answer",
        json!({ "question_id": question.id, "body": "   " }),
    )
    .await;
    assert!(is_error);
    assert_eq!(empty["error"], "missing field body");

    let (wrong_version, is_error) = call(
        &app,
        "canvas_answer",
        json!({ "question_id": question.id, "body": "hi", "version": 9 }),
    )
    .await;
    assert!(is_error);
    assert_eq!(wrong_version["error"], "v9 does not exist in this canvas.");
    app.assert_database_empty("replies").await;

    Ok(())
}

#[laravel::test]
async fn the_catalog_lists_every_block_and_the_documents_shape(app: Application) {
    let (catalog, is_error) = call(&app, "canvas_catalog", json!({})).await;

    assert!(!is_error);
    let blocks = catalog["primitives"].as_array().unwrap().len() + catalog["components"].as_array().unwrap().len();
    assert_eq!(blocks, 31);
    let actions = catalog["components"]
        .as_array()
        .unwrap()
        .iter()
        .find(|block| block["type"] == "actions")
        .expect("actions is a component");
    assert!(actions["fields"].as_array().unwrap().contains(&json!("items*")));
    assert!(catalog["document"]["meta*"]["fields"]["slug*"].is_string());
    assert!(catalog["document"]["frames*"]["fields"]["body*"].is_string());
    for definition in ["md", "refs", "color", "owner", "date"] {
        assert!(catalog["definitions"][definition].is_string(), "{definition}");
    }
}

#[laravel::test]
async fn the_catalog_details_the_blocks_asked_for(app: Application) {
    let (blocks, is_error) = call(
        &app,
        "canvas_catalog",
        json!({ "blocks": ["counters", "block.columns"] }),
    )
    .await;

    assert!(!is_error);
    assert_eq!(blocks["counters"]["properties"]["type"]["const"], "counters");
    assert_eq!(
        blocks["counters"]["properties"]["items"]["items"]["properties"]["label"]["type"],
        "string"
    );
    assert!(blocks["columns"]["examples"].is_array());
    assert_eq!(
        blocks["columns"]["properties"]["columns"]["items"]["items"]["$ref"],
        "#/$defs/block"
    );

    let (unknown, is_error) = call(&app, "canvas_catalog", json!({ "blocks": ["banana"] })).await;
    assert!(is_error);
    assert!(
        unknown["error"]
            .as_str()
            .unwrap()
            .starts_with("block \"banana\" does not exist. Known: kicker")
    );
}

fn app_on(base_path: std::path::PathBuf) -> Application {
    app::testing::configure()
        .with_env("APP_BASE_PATH", base_path.to_string_lossy().into_owned())
        .with_env("DATABASE_URL", "sqlite::memory:")
        .create()
}

fn app_without_build() -> Application {
    app_on(temporary_base_path("mcp-without-build", &[]))
}

fn app_with_build() -> Application {
    let template = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/resources/views/canvas.html")).unwrap();
    let manifest =
        br#"{ "resources/js/canvas/standalone.ts": { "file": "assets/engine.js", "css": ["assets/engine.css"] } }"#;

    app_on(temporary_base_path(
        "mcp-with-build",
        &[
            THEME_VIEW,
            ("resources/views/canvas.html", &template),
            ("public/build/manifest.json", manifest),
            ("public/build/assets/engine.js", b"console.log('motor');"),
            ("public/build/assets/engine.css", b"body { margin: 0; }"),
        ],
    ))
}

#[laravel::test(app = app_without_build)]
async fn exporting_without_a_build_explains_itself(app: Application) {
    publish(standup()).await;

    let (result, is_error) = call(&app, "canvas_export", json!({ "slug": "2026-12-01-standup" })).await;

    assert!(is_error);
    assert_eq!(result["error"], "Run `npm run build`.");
}

#[laravel::test(app = app_with_build)]
async fn exporting_writes_the_self_contained_html(app: Application) {
    publish(standup()).await;
    let folder = temporary_base_path("mcp-export-destination", &[]);

    let (result, is_error) = call(
        &app,
        "canvas_export",
        json!({ "slug": "2026-12-01-standup", "write_to": folder.to_string_lossy() }),
    )
    .await;

    assert!(!is_error, "{result}");
    let file = folder.join("2026-12-01-standup-v1.html");
    assert_eq!(result["path"], file.to_string_lossy().as_ref());
    let html = std::fs::read_to_string(file).unwrap();
    assert!(html.contains("console.log('motor');"));
    assert!(html.contains("canvas-payload"));
}

#[laravel::test]
async fn validate_lists_the_texts_still_to_translate(app: Application) {
    let mut document = standup();
    document["translations"] = json!({ "en": { "/meta/title": "Stand-up of 12/01" } });

    let (result, is_error) = call(
        &app,
        "canvas_validate",
        json!({ "document": document, "missing_translations": "en" }),
    )
    .await;

    assert!(!is_error, "{result}");
    let missing = result["missing"].as_object().unwrap();
    assert!(!missing.contains_key("/meta/title"));
    assert_eq!(missing["/frames/0/title"], document["frames"][0]["title"]);
}

#[laravel::test(app = app_with_build)]
async fn an_export_in_another_language_names_the_file_and_refuses_a_missing_one(app: Application) {
    let mut document = standup();
    document["translations"] = json!({ "en": { "/meta/title": "Stand-up of 12/01" } });
    publish(document).await;
    let folder = temporary_base_path("mcp-export-language", &[]);
    let export =
        |lang: &str| json!({ "slug": "2026-12-01-standup", "write_to": folder.to_string_lossy(), "lang": lang });

    let (english, english_failed) = call(&app, "canvas_export", export("en")).await;
    let (french, french_failed) = call(&app, "canvas_export", export("fr")).await;

    assert!(!english_failed, "{english}");
    assert!(
        english["path"]
            .as_str()
            .unwrap()
            .ends_with("2026-12-01-standup-v1-en.html")
    );
    assert!(french_failed);
    assert_eq!(french["error"], "lang \"fr\" is not in this version. It has: pt, en.");
}
