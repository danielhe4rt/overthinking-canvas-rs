mod common;

use app::actions::specs::{self, CheckInput};
use app::actions::teams;
use app::models::{DecisionEventKind, OutReason, SpecDecision, SpecDecisionEvent, SpecProduct, User, Verdict};
use common::{member, repo_spec_files, studio};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

const PAGE: &str = "/t/studio/specs/overthinking-canvas";
const DECISIONS: &str = "/t/studio/specs/overthinking-canvas/decisions";
const FREEZES: &str = "/t/studio/specs/overthinking-canvas/freezes";

/// The product `overthinking-canvas` of `studio`, checked first on `canvas-laravel` (with
/// coverage for CNV-01/S1) and then on `canvas`.
async fn product() -> SpecProduct {
    let team = studio().await;
    let check = |repo: &str, commit: &str, coverage: Option<Value>| CheckInput {
        product: "overthinking-canvas".to_owned(),
        product_name: Some("Overthinking Canvas".to_owned()),
        repo: repo.to_owned(),
        commit: commit.to_owned(),
        stack: None,
        files: repo_spec_files(),
        coverage,
        dry_run: false,
    };
    let coverage = json!([{ "anchor": "CNV-01/S1", "status": "implemented", "evidence": [{ "path": "app/Publish.php", "line": 9 }] }]);

    specs::check(&team, check("canvas-laravel", "aaa1111", Some(coverage)))
        .await
        .unwrap();
    specs::check(&team, check("canvas", "234d646", None))
        .await
        .unwrap()
        .product
        .unwrap()
}

async fn decision(product: &SpecProduct, anchor: &str) -> Option<SpecDecision> {
    product
        .decisions()
        .filter(SpecDecision::anchor.eq(anchor))
        .first()
        .await
        .unwrap()
}

async fn outsider() -> User {
    let user = create!(User {
        name: "Carla",
        email: "carla@acme.test",
        password: "password",
    })
    .await
    .unwrap();
    teams::create_team(&user, "Acme", false).await.unwrap();

    user
}

#[laravel::test]
async fn the_index_lists_the_products_with_their_repos(app: Application) -> laravel::Result<()> {
    let product = product().await;
    specs::decide(&product, &member().await, "CNV-01/S1", Some(Verdict::In), None, None).await?;
    specs::decide(
        &product,
        &member().await,
        "ENG-07/S3",
        Some(Verdict::Doubt),
        None,
        Some("tooltip under zoom?".to_owned()),
    )
    .await?;
    let spec_count = repo_spec_files()
        .iter()
        .filter(|file| file.path.ends_with("/spec.md"))
        .count();

    app.get("/t/studio/specs")
        .acting_as(&member().await)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Specs/Index")
        .has_count("products", 1)
        .equals("products.0.slug", "overthinking-canvas")
        .equals("products.0.name", "Overthinking Canvas")
        .has_count("products.0.repos", 2)
        .equals("products.0.repos.0.repo", "canvas")
        .equals("products.0.repos.0.commit", "234d646")
        .has("products.0.repos.0.checked_at")
        .equals("products.0.repos.1.repo", "canvas-laravel")
        .equals("products.0.specs", spec_count)
        .equals("products.0.decided", 1)
        .equals("products.0.doubts", 1);

    Ok(())
}

#[laravel::test]
async fn the_review_opens_on_the_repo_checked_last(app: Application) -> laravel::Result<()> {
    let product = product().await;
    specs::decide(&product, &member().await, "CNV-01/S1", Some(Verdict::In), None, None).await?;

    app.get(PAGE)
        .acting_as(&member().await)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Specs/Show")
        .equals("product", json!({ "slug": "overthinking-canvas", "name": "Overthinking Canvas" }))
        .has_count("repos", 2)
        .equals("repos.0.repo", "canvas")
        .equals("repos.0.stack", Value::Null)
        .equals("repo", "canvas")
        .equals("check.repo", "canvas")
        .equals("check.commit", "234d646")
        .has("check.checked_at")
        .has_count("check.roles", 6)
        .has("check.roles_md")
        .has("check.warnings")
        .has("check.specs.0.files.spec_md")
        .has("check.specs.0.files.feature")
        .has("check.specs.0.scenarios.0.steps")
        .equals("coverage", json!({}))
        .equals(
            "decisions",
            json!({ "CNV-01/S1": { "verdict": "in", "reason": null, "note": null, "answer": null, "answered_at": null } }),
        )
        .equals("freeze", Value::Null);

    Ok(())
}

#[laravel::test]
async fn the_timeline_comes_only_when_the_page_asks_for_it(app: Application) -> laravel::Result<()> {
    let product = product().await;
    let user = member().await;
    specs::decide(
        &product,
        &user,
        "ENG-03/S1",
        Some(Verdict::Out),
        Some(OutReason::Discard),
        None,
    )
    .await?;

    let page = app.get(PAGE).acting_as(&user).await.assert_ok().assert_inertia();
    page.missing("timeline");

    let reloaded = page.reload_only(&["timeline"]).await;
    reloaded.equals("timeline.undated", json!([]));
    let events: Vec<Value> = serde_json::from_value(reloaded.prop("timeline.events").unwrap().clone()).unwrap();
    let of_kind = |kind: &str| events.iter().filter(|event| event["kind"] == kind).collect::<Vec<_>>();

    assert_eq!(of_kind("created").len(), 45);
    assert!(of_kind("created").contains(&&json!({
        "at": "2026-12-01T18:14:06", "kind": "created", "spec": "CNV-01", "anchor": null, "text": null,
        "refs": [], "verdict": null, "reason": null, "by": null, "check": null,
    })));
    assert_eq!(of_kind("changed").len(), 14);
    let explore = of_kind("changed")
        .into_iter()
        .find(|event| event["at"] == "2026-12-02T09:57")
        .unwrap();
    assert_eq!(explore["spec"], "ENG-03");
    assert_eq!(explore["refs"], json!(["S1", "S2", "S4", "RN-01", "RN-02", "RN-04"]));

    let checks = of_kind("checked");
    assert_eq!(checks.len(), 1, "only the checks of the repo on screen");
    assert_eq!(checks[0]["check"]["commit"], "234d646");

    let decided = of_kind("decided");
    assert_eq!(decided.len(), 1);
    assert_eq!(decided[0]["anchor"], "ENG-03/S1");
    assert_eq!(decided[0]["spec"], "ENG-03");
    assert_eq!(decided[0]["verdict"], "out");
    assert_eq!(decided[0]["reason"], "discard");
    assert_eq!(decided[0]["by"], "Studio Owner");

    Ok(())
}

#[laravel::test]
async fn another_repo_shows_its_own_coverage_and_the_same_decisions(app: Application) -> laravel::Result<()> {
    let product = product().await;
    specs::decide(&product, &member().await, "CNV-01/S1", Some(Verdict::In), None, None).await?;
    specs::freeze(&product, "v1").await?;

    app.get(format!("{PAGE}?repo=canvas-laravel"))
        .acting_as(&member().await)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Specs/Show")
        .equals("repo", "canvas-laravel")
        .equals("check.commit", "aaa1111")
        .equals(
            "coverage",
            json!({ "CNV-01/S1": { "status": "implemented", "evidence": [{ "path": "app/Publish.php", "line": 9, "snippet": null }], "note": null } }),
        )
        .has_count("decisions", 1)
        .equals("freeze.release", "v1")
        .equals("freeze.tags", json!({ "CNV-01/S1": "@v1" }));

    app.get(format!("{PAGE}?repo=other"))
        .acting_as(&member().await)
        .await
        .assert_not_found();
    app.get("/t/studio/specs/nope")
        .acting_as(&member().await)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn a_decision_is_one_per_anchor_and_a_null_verdict_clears_it(app: Application) -> laravel::Result<()> {
    let product = product().await;
    let user = member().await;

    app.post(DECISIONS)
        .acting_as(&user)
        .from(PAGE)
        .form([("anchor", "CNV-01/S1"), ("verdict", "in")])
        .await
        .assert_redirect_back_without_errors();
    assert_eq!(decision(&product, "CNV-01/S1").await.unwrap().verdict, Verdict::In);

    app.post(DECISIONS)
        .acting_as(&user)
        .from(PAGE)
        .form([("anchor", "CNV-01/S1"), ("verdict", "out")])
        .await
        .assert_redirect_back_without_errors();
    let out = decision(&product, "CNV-01/S1").await.unwrap();
    assert_eq!(out.verdict, Verdict::Out);
    assert_eq!(out.reason, Some(OutReason::Backlog));
    app.assert_database_count("spec_decisions", 1).await;

    app.post(DECISIONS)
        .acting_as(&user)
        .json(json!({ "anchor": "CNV-01/S1", "verdict": "in", "reason": "discard", "note": "for v1" }))
        .await
        .assert_redirect();
    let back_in = decision(&product, "CNV-01/S1").await.unwrap();
    assert_eq!(back_in.reason, None);
    assert_eq!(back_in.note.as_deref(), Some("for v1"));

    app.post(DECISIONS)
        .acting_as(&user)
        .json(json!({ "anchor": "CNV-01/S1", "verdict": null }))
        .await
        .assert_redirect();
    app.assert_database_empty("spec_decisions").await;

    Ok(())
}

#[laravel::test]
async fn a_change_of_verdict_clears_the_answer(app: Application) -> laravel::Result<()> {
    let product = product().await;
    let user = member().await;
    specs::decide(
        &product,
        &member().await,
        "ENG-07/S3",
        Some(Verdict::Doubt),
        None,
        Some("tooltip under zoom?".to_owned()),
    )
    .await?;
    specs::answer(&product, "ENG-07/S3", "yes, it scales with the zoom").await?;

    app.post(DECISIONS)
        .acting_as(&user)
        .json(json!({ "anchor": "ENG-07/S3", "verdict": "doubt", "note": "tooltip under zoom?" }))
        .await
        .assert_redirect();
    let kept = decision(&product, "ENG-07/S3").await.unwrap();
    assert_eq!(kept.answer.as_deref(), Some("yes, it scales with the zoom"));
    assert!(kept.answered_at.is_some());

    app.post(DECISIONS)
        .acting_as(&user)
        .json(json!({ "anchor": "ENG-07/S3", "verdict": "in" }))
        .await
        .assert_redirect();
    let decided = decision(&product, "ENG-07/S3").await.unwrap();
    assert_eq!(decided.verdict, Verdict::In);
    assert_eq!(decided.answer, None);
    assert_eq!(decided.answered_at, None);

    Ok(())
}

async fn log_of(
    product: &SpecProduct,
    anchor: &str,
) -> Vec<(
    DecisionEventKind,
    Option<Verdict>,
    Option<OutReason>,
    Option<String>,
    bool,
)> {
    product
        .decision_events()
        .filter(SpecDecisionEvent::anchor.eq(anchor))
        .order_by(SpecDecisionEvent::id.asc())
        .get()
        .await
        .unwrap()
        .into_iter()
        .map(|event| {
            (
                event.kind,
                event.verdict,
                event.reason,
                event.note,
                event.user_id.is_some(),
            )
        })
        .collect()
}

#[laravel::test]
async fn every_change_of_a_decision_is_logged_and_kept(app: Application) -> laravel::Result<()> {
    let product = product().await;
    let user = member().await;
    let post = |body: Value| app.post(DECISIONS).acting_as(&user).json(body);

    post(json!({ "anchor": "CNV-01/S2", "verdict": "in" }))
        .await
        .assert_redirect();
    post(json!({ "anchor": "CNV-01/S2", "verdict": "in" }))
        .await
        .assert_redirect();
    post(json!({ "anchor": "CNV-01/S2", "verdict": "out", "reason": "backlog" }))
        .await
        .assert_redirect();
    post(json!({ "anchor": "CNV-01/S2", "verdict": "doubt", "note": "who frees the slug?" }))
        .await
        .assert_redirect();
    specs::answer(&product, "CNV-01/S2", "the next publish").await?;
    post(json!({ "anchor": "CNV-01/S2", "verdict": null }))
        .await
        .assert_redirect();

    assert_eq!(
        log_of(&product, "CNV-01/S2").await,
        [
            (DecisionEventKind::Decided, Some(Verdict::In), None, None, true),
            (
                DecisionEventKind::Decided,
                Some(Verdict::Out),
                Some(OutReason::Backlog),
                None,
                true
            ),
            (
                DecisionEventKind::Decided,
                Some(Verdict::Doubt),
                None,
                Some("who frees the slug?".to_owned()),
                true
            ),
            (
                DecisionEventKind::Answered,
                Some(Verdict::Doubt),
                None,
                Some("the next publish".to_owned()),
                false
            ),
            (DecisionEventKind::Cleared, None, None, None, true),
        ]
    );
    app.assert_database_empty("spec_decisions").await;

    post(json!({ "anchor": "CNV-01/S3", "verdict": null }))
        .await
        .assert_redirect();
    assert_eq!(log_of(&product, "CNV-01/S3").await, []);

    Ok(())
}

#[laravel::test]
async fn a_wrong_anchor_verdict_or_reason_is_refused(app: Application) {
    product().await;
    let user = member().await;

    for (body, field) in [
        (json!({ "anchor": "CNV-01", "verdict": "in" }), "anchor"),
        (json!({ "anchor": "CNV-01/RN-01", "verdict": "in" }), "anchor"),
        (json!({ "anchor": "CNV-01/S1", "verdict": "maybe" }), "verdict"),
        (
            json!({ "anchor": "CNV-01/S1", "verdict": "out", "reason": "someday" }),
            "reason",
        ),
    ] {
        app.post(DECISIONS)
            .acting_as(&user)
            .json(body)
            .await
            .assert_unprocessable()
            .assert_invalid(&[field]);
    }
    app.assert_database_empty("spec_decisions").await;
}

#[laravel::test]
async fn a_doubt_blocks_the_freeze(app: Application) -> laravel::Result<()> {
    let product = product().await;
    specs::decide(&product, &member().await, "ENG-07/S3", Some(Verdict::Doubt), None, None).await?;
    specs::answer(&product, "ENG-07/S3", "yes").await?;

    app.post(FREEZES)
        .acting_as(&member().await)
        .json(json!({ "release": "v1" }))
        .await
        .assert_unprocessable()
        .assert_invalid_messages(&[(
            "release",
            "Decide every doubt before you freeze the scope: 1 still open.",
        )]);
    app.post(FREEZES)
        .acting_as(&member().await)
        .json(json!({ "release": "first" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["release"]);
    app.assert_database_empty("spec_freezes").await;

    Ok(())
}

#[laravel::test]
async fn a_freeze_stores_the_tag_of_every_decided_scenario(app: Application) -> laravel::Result<()> {
    let product = product().await;
    specs::decide(&product, &member().await, "CNV-01/S1", Some(Verdict::In), None, None).await?;
    specs::decide(
        &product,
        &member().await,
        "CNV-07/S8",
        Some(Verdict::Out),
        Some(OutReason::Backlog),
        None,
    )
    .await?;
    specs::decide(
        &product,
        &member().await,
        "CNV-07/S9",
        Some(Verdict::Out),
        Some(OutReason::Discard),
        None,
    )
    .await?;

    app.post(FREEZES)
        .acting_as(&member().await)
        .from(PAGE)
        .form([("release", "v1")])
        .await
        .assert_redirect_back_without_errors()
        .assert_session_has("inertia.flash_data", json!({ "toast": "Scope v1 frozen" }));

    let freeze = product.latest_freeze().await?.expect("the freeze is stored");
    assert_eq!(freeze.release, "v1");
    assert_eq!(
        serde_json::to_value(&freeze.tags.0).unwrap(),
        json!({ "CNV-01/S1": "@v1", "CNV-07/S8": "@backlog", "CNV-07/S9": "@discard" })
    );

    Ok(())
}

#[laravel::test]
async fn only_members_of_the_team_review_its_specs(app: Application) {
    product().await;
    let carla = outsider().await;

    app.get("/t/studio/specs").acting_as(&carla).await.assert_not_found();
    app.get(PAGE).acting_as(&carla).await.assert_not_found();
    app.post(DECISIONS)
        .acting_as(&carla)
        .json(json!({ "anchor": "CNV-01/S1", "verdict": "in" }))
        .await
        .assert_not_found();
    app.post(FREEZES)
        .acting_as(&carla)
        .json(json!({ "release": "v1" }))
        .await
        .assert_not_found();
    app.get("/t/studio/specs").await.assert_redirect_to("/login");
    app.post(DECISIONS)
        .form([("anchor", "CNV-01/S1"), ("verdict", "in")])
        .await
        .assert_redirect_to("/login");

    app.assert_database_empty("spec_decisions").await;
    app.assert_database_empty("spec_freezes").await;
}

#[laravel::test]
async fn a_product_of_another_team_is_not_found_inside_my_team(app: Application) -> laravel::Result<()> {
    let carla = outsider().await;
    let acme = app::models::Team::first_where(app::models::Team::slug.eq("acme"))
        .await?
        .unwrap();
    let input = CheckInput {
        product: "secret".to_owned(),
        product_name: None,
        repo: "acme".to_owned(),
        commit: "1".to_owned(),
        stack: None,
        files: repo_spec_files(),
        coverage: None,
        dry_run: false,
    };
    specs::check(&acme, input).await.unwrap();

    app.get("/t/acme/specs/secret").acting_as(&carla).await.assert_ok();
    app.get("/t/studio/specs/secret")
        .acting_as(&member().await)
        .await
        .assert_not_found();

    Ok(())
}
