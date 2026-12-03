mod common;

use common::{STUDIO, THEME_VIEW, engine_payload, member, publish, standup, temporary_base_path};
use laravel::testing::prelude::*;
use serde_json::Value;

const SLUG: &str = "2026-12-01-standup";

fn app_with_build() -> Application {
    let template = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/resources/views/canvas.html")).unwrap();
    let manifest = br#"{"resources/js/canvas/standalone.ts":{"file":"assets/engine.js","isEntry":true}}"#;
    let base = temporary_base_path(
        "labs-with-build",
        &[
            THEME_VIEW,
            ("resources/views/canvas.html", &template),
            ("public/build/manifest.json", manifest),
            ("public/build/assets/engine.js", b"console.log('engine');"),
        ],
    );

    app::testing::configure()
        .with_env("APP_BASE_PATH", base.to_string_lossy().into_owned())
        .with_env("DATABASE_URL", "sqlite::memory:")
        .create()
}

fn lab_document() -> Value {
    let mut document = standup();
    let lab = app::support::canvas::schema()["$defs"]["block.agentlab"]["examples"][0].clone();
    document["frames"][4]["body"] = json!([lab]);
    document
}

fn new_case(id: &str) -> Value {
    json!({ "id": id, "title": "Two services", "messages": [{ "text": "Cleaning and whitening." }] })
}

async fn append(app: &Application, arguments: Value) -> (Value, bool) {
    let response = app
        .post(common::mcp_endpoint().await)
        .json(json!({
            "jsonrpc": "2.0", "id": 1, "method": "tools/call",
            "params": { "name": "canvas_lab_append", "arguments": arguments },
        }))
        .await;
    let body: Value = serde_json::from_str(&response.assert_ok().text()).unwrap();
    let text = body["result"]["content"][0]["text"].as_str().unwrap();

    (
        serde_json::from_str(text).unwrap(),
        body["result"]["isError"] == json!(true),
    )
}

fn adding(add: Value, note: &str) -> Value {
    json!({ "slug": SLUG, "lab": "booking-agent", "add": add, "note": note })
}

async fn payload(app: &Application, path: &str) -> Value {
    let response = app
        .get(format!("{STUDIO}/c/{SLUG}/{path}"))
        .acting_as(&member().await)
        .await;

    engine_payload(&response.assert_ok().text())
}

#[laravel::test]
async fn each_addition_is_a_version_and_an_entry_in_the_history(app: Application) {
    publish(lab_document()).await;

    let (case, refused) = append(
        &app,
        adding(json!({ "cases": [new_case("two")] }), "case: two services"),
    )
    .await;
    assert!(!refused, "{case}");
    assert_eq!(case["version"], 2);
    let (variant, refused) = append(
        &app,
        adding(
            json!({ "variants": [{ "id": "plain", "label": "LLM only", "prompt": "New prompt." }] }),
            "prompt: shorter",
        ),
    )
    .await;
    assert!(!refused, "{variant}");

    let history = &payload(&app, "view").await["labs"]["booking-agent"];
    let entries = history["entries"].as_array().unwrap();
    let parts = history["parts"].as_array().unwrap();
    let versions: Vec<_> = entries.iter().map(|entry| entry["version"].as_i64().unwrap()).collect();
    assert_eq!(versions, [1, 2, 3]);
    assert_eq!(entries[1]["note"], "case: two services");
    assert_eq!(entries[1]["author"], "agent");
    assert_eq!(entries[0]["cases"].as_array().unwrap().len(), 2);
    assert_eq!(entries[1]["cases"].as_array().unwrap().len(), 3);
    assert_eq!(
        entries[0]["runs"], entries[2]["runs"],
        "parts that did not change are shared"
    );
    let prompt_of =
        |entry: &Value| parts[usize::try_from(entry["variants"][0].as_u64().unwrap()).unwrap()]["prompt"].clone();
    assert_ne!(prompt_of(&entries[1]), "New prompt.");
    assert_eq!(prompt_of(&entries[2]), "New prompt.");
}

#[laravel::test]
async fn an_old_version_knows_only_its_own_past(app: Application) {
    publish(lab_document()).await;
    append(&app, adding(json!({ "cases": [new_case("two")] }), "case")).await;

    let first = payload(&app, "view?v=1").await;

    assert_eq!(first["labs"]["booking-agent"]["entries"].as_array().unwrap().len(), 1);
}

#[laravel::test]
async fn a_version_that_leaves_the_lab_alone_adds_no_entry(app: Application) {
    publish(lab_document()).await;
    let mut other = lab_document();
    other["meta"]["title"] = json!("Another title");
    publish(other).await;

    let history = payload(&app, "view").await;

    assert_eq!(history["labs"]["booking-agent"]["entries"].as_array().unwrap().len(), 1);
}

#[laravel::test]
async fn an_addition_is_refused_with_the_reason(app: Application) {
    publish(lab_document()).await;
    let same_case = lab_document()["frames"][4]["body"][0]["cases"][0].clone();
    let mut stale = adding(json!({ "cases": [new_case("two")] }), "stale");
    stale["base_version"] = json!(7);
    let mut elsewhere = adding(json!({ "cases": [] }), "x");
    elsewhere["lab"] = json!("ghost");

    for (arguments, reason) in [
        (adding(json!({ "cases": [same_case] }), "same"), "nothing new"),
        (adding(json!({ "title": "No" }), "title"), "add.title does not exist"),
        (
            adding(json!({ "runs": [{ "case": "ghost", "variant": "plain" }] }), "run"),
            "case \"ghost\" does not exist",
        ),
        (stale, "the latest version is v1"),
        (elsewhere, "Labs of this canvas: booking-agent"),
    ] {
        let (answer, refused) = append(&app, arguments).await;

        assert!(refused, "{answer}");
        assert!(
            answer.to_string().replace("\\", "").contains(reason),
            "{reason} not in {answer}"
        );
    }
    let (no_note, refused) = append(
        &app,
        json!({ "slug": SLUG, "lab": "booking-agent", "add": { "cases": [] } }),
    )
    .await;
    assert!(refused);
    assert_eq!(no_note["error"], "missing field note");
    app.assert_database_count("canvas_versions", 1).await;
}

#[laravel::test(app = app_with_build)]
async fn an_export_carries_the_history_only_when_the_lab_allows_it(app: Application) {
    publish(lab_document()).await;
    assert!(payload(&app, "export").await.get("labs").is_none());

    let mut open = lab_document();
    open["frames"][4]["body"][0]["export_history"] = json!(true);
    publish(open).await;

    let exported = payload(&app, "export").await;
    assert_eq!(
        exported["labs"]["booking-agent"]["entries"].as_array().unwrap().len(),
        2
    );
}

#[laravel::test]
async fn a_canvas_without_a_lab_sends_no_history(app: Application) {
    publish(standup()).await;

    assert!(payload(&app, "view").await.get("labs").is_none());
}
