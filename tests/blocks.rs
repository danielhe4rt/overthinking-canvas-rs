mod common;

use app::actions::canvases::{Draft, validate};
use common::standup;
use laravel::testing::prelude::*;
use serde_json::Value;

const NEW_BLOCKS: [&str; 2] = ["legend", "decisions"];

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
