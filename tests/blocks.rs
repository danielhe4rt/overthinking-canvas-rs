mod common;

use app::actions::canvases::{Draft, validate};
use common::standup;
use laravel::testing::prelude::*;
use serde_json::Value;

const NEW_BLOCKS: [&str; 6] = ["legend", "decisions", "flow", "entities", "gates", "agentlab"];

fn with_block(block: Value) -> Value {
    let mut document = standup();
    document["frames"][4]["body"] = json!([block]);
    document
}

#[laravel::test]
async fn the_examples_of_the_new_blocks_are_valid() {
    let schema = app::support::canvas::schema();
    for block in NEW_BLOCKS {
        let examples = schema["$defs"][format!("block.{block}")]["examples"]
            .as_array()
            .unwrap();
        for example in examples {
            let mut document = with_block(example.clone());
            document["statuses"] = json!({
                "merged": { "label": "MERGED", "tone": "ok" },
                "draft": { "label": "DRAFT", "tone": "warn" },
                "local": { "label": "LOCAL", "tone": "bad" },
            });

            let validation = validate(&Draft::new(document)).await;

            assert_eq!(validation.errors, Vec::<String>::new(), "{block}: {example}");
            assert_eq!(validation.warnings, Vec::<String>::new(), "{block}: {example}");
        }
    }
}

#[laravel::test]
async fn a_table_cell_takes_a_status_key_or_an_inline_status() {
    let mut document = with_block(json!({
        "type": "table",
        "columns": ["PR", "State"],
        "rows": [
            ["#1208", { "status": "draft" }],
            ["#1220", { "status": { "label": "MERGED", "tone": "ok" } }],
        ],
    }));
    document["statuses"] = json!({ "draft": { "label": "DRAFT", "tone": "warn", "text": "PR open, not merged" } });

    let validation = validate(&Draft::new(document)).await;

    assert_eq!(validation.errors, Vec::<String>::new());
    assert_eq!(validation.warnings, Vec::<String>::new());
}

#[laravel::test]
async fn a_status_key_missing_from_statuses_is_a_warning() {
    let document = with_block(json!({
        "type": "table",
        "columns": ["PR", "State"],
        "rows": [["#1208", { "status": "draft" }], ["#1209", { "status": "draft" }]],
    }));

    let validation = validate(&Draft::new(document)).await;

    assert!(validation.is_valid(), "{:?}", validation.errors);
    assert_eq!(
        validation.warnings,
        ["status \"draft\" is not in statuses: it shows as a gray pill"]
    );
}

#[laravel::test]
async fn a_status_entry_needs_a_label_and_a_known_tone() {
    let mut document = standup();
    document["statuses"] = json!({ "draft": { "tone": "orange" } });

    let validation = validate(&Draft::new(document)).await;

    assert_eq!(validation.errors.len(), 2, "{:?}", validation.errors);
    assert!(
        validation
            .errors
            .iter()
            .any(|error| error.starts_with("$.statuses.draft"))
    );
}

#[laravel::test]
async fn a_decision_takes_a_built_in_state_without_statuses() {
    let document = with_block(json!({
        "type": "decisions",
        "items": [
            { "title": "Ship on the 10th", "status": "recommended" },
            { "title": "Hold edits on a closed day", "status": "open", "pick": "Hold them." },
        ],
    }));

    let validation = validate(&Draft::new(document)).await;

    assert_eq!(validation.errors, Vec::<String>::new());
    assert_eq!(validation.warnings, Vec::<String>::new());
}

#[laravel::test]
async fn a_built_in_decision_state_outside_decisions_is_still_unknown() {
    let document = with_block(json!({
        "type": "table",
        "columns": ["Topic", "State"],
        "rows": [["Ship date", { "status": "open" }]],
    }));

    let validation = validate(&Draft::new(document)).await;

    assert_eq!(
        validation.warnings,
        ["status \"open\" is not in statuses: it shows as a gray pill"]
    );
}

#[laravel::test]
async fn superseded_by_must_name_a_decision_of_the_same_block() {
    let document = with_block(json!({
        "type": "decisions",
        "items": [
            { "id": "first", "title": "No deletes in v1", "superseded_by": "second" },
            { "id": "first", "title": "Delete what we created" },
            { "title": "Hold edits", "superseded_by": "missing" },
        ],
    }));

    let validation = validate(&Draft::new(document)).await;

    assert_eq!(
        validation.errors,
        [
            "$.frames[4].body[0]: decision id \"first\" repeats",
            "$.frames[4].body[0].items[0].superseded_by: decision \"second\" does not exist in this block",
            "$.frames[4].body[0].items[2].superseded_by: decision \"missing\" does not exist in this block",
        ]
    );
}

#[laravel::test]
async fn a_flow_names_only_its_own_nodes_and_groups() {
    let document = with_block(json!({
        "type": "flow",
        "groups": [{ "id": "lane", "label": "Lane" }],
        "nodes": [
            { "id": "a", "label": "Start", "group": "lane" },
            { "id": "a", "label": "Again" },
            { "id": "b", "label": "End", "group": "ghost" },
        ],
        "edges": [{ "from": "a", "to": "b" }, { "from": "b", "to": "c" }],
    }));

    let validation = validate(&Draft::new(document)).await;

    assert_eq!(
        validation.errors,
        [
            "$.frames[4].body[0]: node id \"a\" repeats",
            "$.frames[4].body[0].edges[1].to: node \"c\" does not exist",
            "$.frames[4].body[0].nodes[2].group: group \"ghost\" does not exist",
        ]
    );
}

#[laravel::test]
async fn a_flow_node_takes_plain_labels_within_the_limit() {
    let label = "x".repeat(81);
    let document = with_block(json!({ "type": "flow", "nodes": [{ "id": "a", "label": label }] }));

    let validation = validate(&Draft::new(document)).await;

    assert_eq!(validation.errors.len(), 1, "{:?}", validation.errors);
    assert!(validation.errors[0].starts_with("$.frames[4].body[0].nodes[0].label"));
}

#[laravel::test]
async fn a_relation_names_tables_and_columns_that_exist() {
    let document = with_block(json!({
        "type": "entities",
        "tables": [
            { "name": "bookings", "columns": [{ "name": "id" }, { "name": "clinic_id" }, { "name": "id" }] },
            { "name": "clinics", "columns": [{ "name": "id" }] },
        ],
        "relations": [
            { "from": "bookings", "from_column": "clinic_ref", "to": "clinics", "to_column": "id" },
            { "from": "refunds", "to": "bookings" },
        ],
    }));

    let validation = validate(&Draft::new(document)).await;

    assert_eq!(
        validation.errors,
        [
            "$.frames[4].body[0].tables[0]: column \"id\" repeats",
            "$.frames[4].body[0].relations[0].from_column: column \"bookings.clinic_ref\" does not exist",
            "$.frames[4].body[0].relations[1].from: table \"refunds\" does not exist",
        ]
    );
}

#[laravel::test]
async fn a_gate_row_gives_one_state_per_step() {
    let document = with_block(json!({
        "type": "gates",
        "steps": [{ "label": "Flag" }, { "label": "Switch" }, { "label": "Connection" }],
        "rows": [
            { "title": "Safety violations", "states": ["pass", "pass", "pass"] },
            { "title": "Inspections", "states": ["pass", "fail"] },
        ],
    }));

    let validation = validate(&Draft::new(document)).await;

    assert_eq!(
        validation.errors,
        ["$.frames[4].body[0].rows[1].states: 2 states for 3 steps; give one per step"]
    );
}

#[laravel::test]
async fn a_timeline_event_takes_a_time_of_day() {
    let mut document = with_block(json!({
        "type": "timeline",
        "start": "2026-11-23",
        "end": "2026-11-25",
        "events": [{ "date": "2026-11-24", "time": "01:45", "title": "Draft PRs" }],
    }));
    document["frames"][4]["width"] = json!(2400);

    let valid = validate(&Draft::new(document.clone())).await;
    document["frames"][4]["body"][0]["events"][0]["time"] = json!("25:00");
    let invalid = validate(&Draft::new(document)).await;

    assert_eq!(valid.errors, Vec::<String>::new());
    assert_eq!(invalid.errors.len(), 1, "{:?}", invalid.errors);
    assert!(invalid.errors[0].starts_with("$.frames[4].body[0].events[0].time"));
}

#[laravel::test]
async fn an_item_takes_a_detail_with_body_and_refs() {
    let mut document = with_block(json!({
        "type": "flow",
        "nodes": [
            {
                "id": "push",
                "label": "Push job",
                "detail": { "title": "Why it waits", "body": "It runs **after** the day closes.\n\nRetry up to 1 h.", "refs": "#34" },
            },
            { "id": "done", "label": "Done" },
        ],
        "edges": [{ "from": "push", "to": "done" }],
    }));

    let valid = validate(&Draft::new(document.clone())).await;
    document["frames"][4]["body"][0]["nodes"][1]["detail"] = json!({ "refs": "#34" });
    let missing_body = validate(&Draft::new(document.clone())).await;
    document["frames"][4]["body"][0]["nodes"][1]["detail"] = json!({ "body": "ok", "image": "x.png" });
    let unknown_key = validate(&Draft::new(document)).await;

    assert_eq!(valid.errors, Vec::<String>::new());
    assert_eq!(missing_body.errors.len(), 1, "{:?}", missing_body.errors);
    assert!(missing_body.errors[0].starts_with("$.frames[4].body[0].nodes[1].detail"));
    assert_eq!(unknown_key.errors.len(), 1, "{:?}", unknown_key.errors);
    assert!(unknown_key.errors[0].starts_with("$.frames[4].body[0].nodes[1].detail"));
}

fn lab() -> Value {
    app::support::canvas::schema()["$defs"]["block.agentlab"]["examples"][0].clone()
}

async fn errors_of(block: Value) -> Vec<String> {
    validate(&Draft::new(with_block(block))).await.errors
}

#[laravel::test]
async fn a_lab_refuses_what_it_does_not_declare() {
    let mut block = lab();
    block["variants"][1]["cutoffs"] = json!(["ghost"]);
    block["runs"][0]["case"] = json!("nowhere");
    block["runs"][1]["rows"][0]["values"] = json!({ "room": "2" });
    block["runs"][1]["rows"][0]["signals"] = json!({ "luck": 10 });
    block["cases"][0]["expected"]["rows"][0] = json!({ "floor": 1 });

    let errors = errors_of(block).await.join("\n");

    for expected in [
        "variants[1].cutoffs: cutoff \"ghost\" does not exist",
        "runs[0].case: case \"nowhere\" does not exist",
        "runs[1]: value \"room\" is not in columns",
        "signals: cutoff \"luck\" does not exist",
        "cases[0].expected: value \"floor\" is not in columns",
    ] {
        assert!(errors.contains(expected), "{expected} not in {errors}");
    }
}

#[laravel::test]
async fn a_lab_refuses_repeated_ids_and_a_second_run_of_the_same_case() {
    let mut block = lab();
    let case = block["cases"][0].clone();
    let run = block["runs"][0].clone();
    block["cases"].as_array_mut().unwrap().push(case);
    block["runs"].as_array_mut().unwrap().push(run);

    let errors = errors_of(block).await.join("\n");

    assert!(errors.contains("case \"clear\" repeats"), "{errors}");
    assert!(
        errors.contains("case \"clear\" already has a run of variant \"plain\""),
        "{errors}"
    );
}

#[laravel::test]
async fn what_an_agent_recorded_is_not_read_as_canvas_owners_or_translations() {
    let mut block = lab();
    block["columns"] = json!([{ "key": "owner", "label": "Owner" }, { "key": "status", "label": "Status" }]);
    block["cases"][0]["expected"] = json!({ "rows": [{ "owner": "Nobody", "status": "lost" }] });
    block["cases"][1]["expected"] = json!({ "rows": [] });
    for run in block["runs"].as_array_mut().unwrap() {
        run["rows"] = json!([{ "values": { "owner": "Nobody", "status": "lost" } }]);
    }
    let document = with_block(block);

    let validation = validate(&Draft::new(document.clone())).await;
    let texts = app::support::canvas::translatable_pointers(&document);

    assert_eq!(validation.errors, Vec::<String>::new());
    assert_eq!(validation.warnings, Vec::<String>::new());
    assert!(texts.contains(&"/frames/4/body/0/cases/0/title".to_owned()));
    let recorded = ["/prompt", "/messages/", "/values/", "/reply"];
    assert!(
        texts
            .iter()
            .all(|pointer| recorded.iter().all(|part| !pointer.contains(part))),
        "{texts:?}"
    );
}
