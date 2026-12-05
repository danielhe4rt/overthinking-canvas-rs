mod common;

use std::collections::BTreeMap;

use app::actions::specs::{self, CheckInput};
use app::actions::teams;
use app::models::{SpecCheck, SpecDecision, SpecFreeze, SpecProduct, Team, User, Verdict};
use common::{repo_spec_files, studio};
use laravel::db::Json;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

const PRODUCT: &str = "overthinking-canvas";
const CNV_01: &str = "docs/specs/publish-canvas-version/spec.md";

fn remote_app() -> Application {
    app::testing::configure().with_env("MCP_LOCAL_FILES", "false").create()
}

/// Calls a tool as the local agent, or with `token`, and returns its JSON and whether it is an
/// error.
async fn call(app: &Application, token: Option<&str>, tool: &str, arguments: Value) -> (Value, bool) {
    let request = app.post(common::mcp_endpoint().await).json(json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/call",
        "params": { "name": tool, "arguments": arguments },
    }));
    let response = match token {
        Some(token) => request.header("authorization", format!("Bearer {token}")).await,
        None => request.await,
    };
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

fn files_json() -> Value {
    repo_spec_files()
        .into_iter()
        .map(|file| json!({ "path": file.path, "content": file.content }))
        .collect()
}

fn check_arguments() -> Value {
    json!({
        "product": PRODUCT,
        "product_name": "Overthinking Canvas",
        "repo": "canvas",
        "commit": "234d646",
        "stack": "rust",
        "files": files_json(),
        "coverage": [
            {
                "anchor": "CNV-01/S1",
                "status": "implemented",
                "evidence": [{ "path": "src/actions/canvases/publish.rs", "line": 20, "snippet": { "start": 18, "lines": ["a", "b"] } }],
            },
            { "anchor": "CNV-01/RN-02", "status": "partial", "note": "no test" },
        ],
    })
}

/// A check of this repository for `team`, stored through the action.
async fn checked_product(team: &Team, repo: &str) -> SpecProduct {
    let input = CheckInput {
        product: PRODUCT.to_owned(),
        product_name: None,
        repo: repo.to_owned(),
        commit: "234d646".to_owned(),
        stack: None,
        files: repo_spec_files(),
        coverage: None,
        dry_run: false,
    };

    specs::check(team, input)
        .await
        .expect("the specs of this repository are valid")
        .product
        .expect("the check stores the product")
}

async fn decide(product: &SpecProduct, anchor: &str, verdict: Verdict, note: Option<&str>) -> SpecDecision {
    create!(SpecDecision {
        spec_product_id: product.id,
        anchor,
        verdict,
        note: note.map(str::to_owned),
    })
    .await
    .unwrap()
}

#[laravel::test]
async fn a_valid_check_creates_the_product_and_answers_the_review_url(app: Application) -> laravel::Result<()> {
    let spec_count = repo_spec_files()
        .iter()
        .filter(|file| file.path.ends_with("/spec.md"))
        .count();

    let (result, is_error) = call(&app, None, "spec_check", check_arguments()).await;

    assert!(!is_error, "{result}");
    assert_eq!(result["product"], PRODUCT);
    assert_eq!(result["repo"], "canvas");
    assert_eq!(result["specs"], spec_count);
    assert!(result["scenarios"].as_u64().unwrap() > 200);
    assert_eq!(
        result["url"],
        "http://127.0.0.1:8090/t/studio/specs/overthinking-canvas?repo=canvas"
    );
    assert_eq!(result["doubts"], json!([]));
    assert_eq!(result["dry_run"], false);

    let product = studio()
        .await
        .spec_products()
        .filter(SpecProduct::slug.eq(PRODUCT))
        .first()
        .await?
        .expect("the product is created");
    assert_eq!(product.name, "Overthinking Canvas");
    let check = SpecCheck::find_or_fail(result["check"].as_i64().unwrap()).await?;
    assert_eq!(check.spec_product_id, product.id);
    assert_eq!(check.commit, "234d646");
    assert_eq!(check.stack.as_deref(), Some("rust"));
    assert_eq!(check.document.0.specs.len(), spec_count);
    assert_eq!(check.coverage.0.len(), 2);
    assert_eq!(
        serde_json::to_value(&check.coverage.0["CNV-01/RN-02"]).unwrap(),
        json!({ "status": "partial", "evidence": [], "note": "no test" })
    );

    let mut again = check_arguments();
    again["commit"] = json!("03dfa4a");
    let (second, _) = call(&app, None, "spec_check", again).await;
    assert_ne!(second["check"], result["check"]);
    app.assert_database_count("spec_products", 1).await;
    app.assert_database_count("spec_checks", 2).await;
    assert_eq!(SpecCheck::find_or_fail(check.id).await?.commit, "234d646");

    Ok(())
}

#[laravel::test]
async fn a_broken_spec_is_refused_and_nothing_is_stored(app: Application) {
    let mut arguments = check_arguments();
    let files = arguments["files"].as_array_mut().unwrap();
    let spec = files.iter_mut().find(|file| file["path"] == CNV_01).unwrap();
    spec["content"] = json!(spec["content"].as_str().unwrap().replace("## Rules\n", ""));

    let (result, is_error) = call(&app, None, "spec_check", arguments).await;

    assert!(is_error);
    assert_eq!(
        result,
        json!({ "errors": [format!("{CNV_01} (CNV-01): has no section \"## Rules\"")] })
    );
    app.assert_database_empty("spec_products").await;
    app.assert_database_empty("spec_checks").await;
}

#[laravel::test]
async fn a_coverage_status_outside_the_list_is_refused(app: Application) {
    let mut arguments = check_arguments();
    arguments["coverage"] = json!([{ "anchor": "CNV-01/S1", "status": "done" }]);

    let (result, is_error) = call(&app, None, "spec_check", arguments).await;

    assert!(is_error);
    assert_eq!(
        result["errors"],
        json!(["coverage 0: CNV-01/S1 has the status \"done\": the status must be implemented, partial or missing"])
    );
    app.assert_database_empty("spec_checks").await;
}

#[laravel::test]
async fn a_dry_run_validates_and_stores_nothing(app: Application) {
    let mut arguments = check_arguments();
    arguments["dry_run"] = json!(true);
    arguments["coverage"] = json!([{ "anchor": "CNV-01/S99", "status": "missing" }]);

    let (result, is_error) = call(&app, None, "spec_check", arguments).await;

    assert!(!is_error, "{result}");
    assert_eq!(result["dry_run"], true);
    assert_eq!(result["url"], Value::Null);
    assert_eq!(result["check"], Value::Null);
    assert!(result["specs"].as_u64().unwrap() >= 45);
    assert_eq!(
        result["warnings"],
        json!(["coverage (CNV-01): the anchor CNV-01/S99 does not exist in the specs"])
    );
    app.assert_database_empty("spec_products").await;
    app.assert_database_empty("spec_checks").await;
}

#[laravel::test]
async fn files_must_be_a_list_of_paths_and_contents(app: Application) {
    let mut arguments = check_arguments();
    arguments["files"] = json!([{ "path": CNV_01 }]);

    let (result, is_error) = call(&app, None, "spec_check", arguments).await;

    assert!(is_error);
    assert_eq!(result["error"], "files must be a list of { path, content }");
}

#[laravel::test(app = remote_app)]
async fn another_team_does_not_see_the_product(app: Application) -> laravel::Result<()> {
    let product = checked_product(&studio().await, "canvas").await;
    decide(&product, "ENG-07/S3", Verdict::Doubt, Some("tooltip under zoom?")).await;
    let outsider = create!(User {
        name: "acme",
        email: "owner@acme.test",
        password: "password",
    })
    .await?;
    let acme = teams::create_team(&outsider, "Acme", false).await?;
    let token = teams::issue_token(&outsider, &acme, "claude").await?.plain;

    for tool in ["spec_doubts", "spec_scope"] {
        let (result, is_error) = call(&app, Some(&token), tool, json!({ "product": PRODUCT })).await;
        assert!(is_error);
        assert_eq!(
            result["error"],
            "the product \"overthinking-canvas\" does not exist. Send a spec_check first."
        );
    }
    let (_, is_error) = call(
        &app,
        Some(&token),
        "spec_answer",
        json!({ "product": PRODUCT, "anchor": "ENG-07/S3", "answer": "mine" }),
    )
    .await;
    assert!(is_error);

    let (result, _) = call(&app, Some(&token), "spec_check", check_arguments()).await;
    assert_eq!(
        result["url"],
        "http://127.0.0.1:8090/t/acme/specs/overthinking-canvas?repo=canvas"
    );
    app.assert_database_count("spec_products", 2).await;
    let doubt = product.decisions().first().await?.unwrap();
    assert_eq!(doubt.answer, None);

    Ok(())
}

#[laravel::test]
async fn the_agent_lists_and_answers_the_doubts(app: Application) -> laravel::Result<()> {
    let product = checked_product(&studio().await, "canvas").await;
    decide(&product, "ENG-07/S3", Verdict::Doubt, Some("tooltip under zoom?")).await;
    decide(&product, "OLD-01/S1", Verdict::Doubt, None).await;
    let settled = decide(&product, "CNV-01/S1", Verdict::In, None).await;

    let (listed, is_error) = call(&app, None, "spec_doubts", json!({ "product": PRODUCT })).await;
    assert!(!is_error, "{listed}");
    let anchors: Vec<&str> = listed
        .as_array()
        .unwrap()
        .iter()
        .map(|doubt| doubt["anchor"].as_str().unwrap())
        .collect();
    assert_eq!(anchors, ["ENG-07/S3", "OLD-01/S1"]);
    assert_eq!(listed[0]["note"], "tooltip under zoom?");
    assert_eq!(listed[0]["answer"], Value::Null);
    assert!(listed[0]["spec_title"].is_string());
    assert!(listed[0]["scenario_title"].is_string());
    assert_eq!(listed[1]["spec_title"], Value::Null);
    assert_eq!(listed[1]["scenario_title"], Value::Null);

    let (answered, is_error) = call(
        &app,
        None,
        "spec_answer",
        json!({ "product": PRODUCT, "anchor": "ENG-07/S3", "answer": "yes, it scales with the zoom" }),
    )
    .await;
    assert!(!is_error, "{answered}");
    assert_eq!(answered["verdict"], "doubt");
    assert_eq!(answered["answer"], "yes, it scales with the zoom");
    let doubt = SpecDecision::first_where(SpecDecision::anchor.eq("ENG-07/S3"))
        .await?
        .unwrap();
    assert_eq!(doubt.answer.as_deref(), Some("yes, it scales with the zoom"));
    assert!(doubt.answered_at.is_some());
    assert_eq!(doubt.verdict, Verdict::Doubt);

    call(
        &app,
        None,
        "spec_answer",
        json!({ "product": PRODUCT, "anchor": "ENG-07/S3", "answer": "no, it keeps its size" }),
    )
    .await;
    let (listed, _) = call(&app, None, "spec_doubts", json!({ "product": PRODUCT })).await;
    assert_eq!(listed[0]["answer"], "no, it keeps its size");

    let (refused, is_error) = call(
        &app,
        None,
        "spec_answer",
        json!({ "product": PRODUCT, "anchor": "CNV-01/S1", "answer": "it is done" }),
    )
    .await;
    assert!(is_error);
    assert_eq!(
        refused["error"],
        "CNV-01/S1 has no doubt in \"overthinking-canvas\". See spec_doubts."
    );
    assert_eq!(SpecDecision::find_or_fail(settled.id).await?.answer, None);

    let (unknown, is_error) = call(&app, None, "spec_doubts", json!({ "product": "nope" })).await;
    assert!(is_error);
    assert_eq!(
        unknown["error"],
        "the product \"nope\" does not exist. Send a spec_check first."
    );

    Ok(())
}

#[laravel::test]
async fn the_scope_is_the_latest_freeze_and_the_feature_paths(app: Application) -> laravel::Result<()> {
    let product = checked_product(&studio().await, "canvas-laravel").await;
    checked_product(&studio().await, "canvas").await;

    let (before, is_error) = call(&app, None, "spec_scope", json!({ "product": PRODUCT })).await;
    assert!(!is_error, "{before}");
    assert_eq!(before["freeze"], Value::Null);
    let repos: Vec<&str> = before["repos"]
        .as_array()
        .unwrap()
        .iter()
        .map(|repo| repo["repo"].as_str().unwrap())
        .collect();
    assert_eq!(repos, ["canvas", "canvas-laravel"]);

    let tags = |entries: &[(&str, &str)]| {
        Json(
            entries
                .iter()
                .map(|(anchor, tag)| (anchor.to_string(), tag.to_string()))
                .collect::<BTreeMap<_, _>>(),
        )
    };
    create!(SpecFreeze {
        spec_product_id: product.id,
        release: "v1",
        tags: tags(&[("CNV-01/S1", "@v1")]),
    })
    .await?;
    create!(SpecFreeze {
        spec_product_id: product.id,
        release: "v2",
        tags: tags(&[("CNV-01/S1", "@v2"), ("CNV-07/S8", "@backlog")]),
    })
    .await?;

    let (scope, _) = call(&app, None, "spec_scope", json!({ "product": PRODUCT })).await;

    assert_eq!(scope["product"], PRODUCT);
    assert_eq!(scope["freeze"]["release"], "v2");
    assert!(scope["freeze"]["created_at"].is_string());
    assert_eq!(
        scope["freeze"]["tags"],
        json!([{ "anchor": "CNV-01/S1", "tag": "@v2" }, { "anchor": "CNV-07/S8", "tag": "@backlog" }])
    );
    assert_eq!(scope["repos"][0]["commit"], "234d646");
    assert!(
        scope["repos"][0]["features"]
            .as_array()
            .unwrap()
            .contains(&json!({ "spec": "CNV-01", "path": "docs/specs/publish-canvas-version/scenarios.feature" }))
    );

    Ok(())
}
