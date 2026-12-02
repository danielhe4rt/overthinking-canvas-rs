mod common;

use app::actions::canvases::{Draft, validate};
use app::support::canvas::{FrameChanges, Pin, Summary, plain_text};
use common::{fixture_path, standup};
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_standup_fixture_is_valid_without_warnings() {
    let validation = validate(&Draft::new(standup())).await;

    assert_eq!(validation.errors, Vec::<String>::new());
    assert_eq!(validation.warnings, Vec::<String>::new());
    assert!(validation.transcript.is_none());
}

#[laravel::test]
async fn an_unknown_block_type_lists_the_known_ones() {
    let mut document = standup();
    document["frames"][1]["body"][0] = json!({ "type": "banana", "items": [] });

    let validation = validate(&Draft::new(document)).await;

    assert_eq!(validation.errors.len(), 1);
    assert!(
        validation.errors[0].starts_with("$.frames[1].body[0]: type \"banana\" unknown. Known: kicker, text,"),
        "{:?}",
        validation.errors
    );
}

#[laravel::test]
async fn schema_errors_name_the_field() {
    let mut document = standup();
    document["meta"]["date"] = json!("01/12/2026");
    document["meta"]["extra"] = json!(true);
    document["frames"][0].as_object_mut().unwrap().remove("id");
    document["layout"]["gap"] = json!(20);
    document["links"][0]["label"] = json!("a label far too long to fit in the space");

    let errors = validate(&Draft::new(document)).await.errors;

    assert!(
        errors.contains(&"$.meta.date: does not match ^\\d{4}-\\d{2}-\\d{2}$".to_owned()),
        "{errors:?}"
    );
    assert!(
        errors.contains(&"$.meta: field \"extra\" does not exist in the schema".to_owned()),
        "{errors:?}"
    );
    assert!(errors.contains(&"$.frames[0]: missing \"id\"".to_owned()), "{errors:?}");
    assert!(errors.contains(&"$.layout.gap: less than 60".to_owned()), "{errors:?}");
    assert!(
        errors.contains(&"$.links[0].label: more than 28 characters".to_owned()),
        "{errors:?}"
    );
}

#[laravel::test]
async fn a_wrong_type_and_an_unmatched_shape_are_reported() {
    let mut document = standup();
    document["frames"][0]["width"] = json!("wide");
    document["frames"][0]["band"] = json!(["red"]);

    let errors = validate(&Draft::new(document)).await.errors;

    assert!(
        errors.contains(&"$.frames[0].width: expected integer, got string".to_owned()),
        "{errors:?}"
    );
    assert!(
        errors.contains(&"$.frames[0].band: does not match any of the accepted shapes".to_owned()),
        "{errors:?}"
    );
}

#[laravel::test]
async fn a_link_to_a_missing_frame_is_refused() {
    let mut document = standup();
    document["links"][0]["to"] = json!("does-not-exist");

    let errors = validate(&Draft::new(document)).await.errors;

    assert_eq!(errors, ["links[0].to: frame \"does-not-exist\" does not exist"]);
}

#[laravel::test]
async fn frame_references_are_checked_across_the_document() {
    let mut document = standup();
    document["frames"][1]["id"] = json!("abertura");
    document["tour"] = json!(["abertura", { "frame": "gone" }]);
    document["layout"]["rows"] = json!([["abertura", "fila", "fila"], ["mensagem", "riscos", "acoes", "ghost"]]);

    let errors = validate(&Draft::new(document)).await.errors;

    assert_eq!(
        errors,
        [
            "repeated frame ids: abertura",
            "tour[1]: frame \"gone\" does not exist",
            "layout.rows: frame \"ghost\" does not exist",
            "layout.rows: frame \"fila\" is in two rows",
        ]
    );
}

#[laravel::test]
async fn a_frame_missing_from_the_rows_is_refused() {
    let mut document = standup();
    document["layout"]["rows"] = json!([["abertura", "quinta", "fila"], ["mensagem", "acoes"]]);

    let errors = validate(&Draft::new(document)).await.errors;

    assert_eq!(errors, ["layout.rows: frame \"riscos\" is not in any row"]);
}

#[laravel::test]
async fn warnings_point_at_unknown_owners_dashes_and_a_second_actions_block() {
    let mut document = standup();
    document["frames"][2]["owner"] = json!("zeca");
    document["frames"][1]["title"] = json!("Thursday \u{2014} delivery");
    document["frames"][4]["body"]
        .as_array_mut()
        .unwrap()
        .push(json!({ "type": "actions", "owners": ["bia"], "items": [{ "owner": "bia", "text": "Another" }] }));

    let validation = validate(&Draft::new(document)).await;

    assert!(validation.is_valid(), "{:?}", validation.errors);
    assert_eq!(
        validation.warnings,
        [
            "owner \"zeca\" does not exist in people",
            "owner \"bia\" does not exist in people",
            "1 em dash(es) \"\u{2014}\" in the text: rewrite without them",
            "more than one actions block: the progress bar and Copy (.md) expect only one",
        ]
    );
}

#[laravel::test]
async fn the_transcript_is_parsed_with_aliases_and_redacted() {
    let draft = Draft::from_file(fixture_path("standup-transcript/canvas.json"))
        .await
        .expect("the fixture reads");

    let validation = validate(&draft).await;
    let transcript = serde_json::to_value(validation.transcript.expect("the transcript loads")).unwrap();

    assert_eq!(validation.warnings, Vec::<String>::new());
    assert_eq!(
        transcript,
        json!([
            { "t": "00:00:56", "lines": [
                ["ana", "Hey,"],
                ["daniel", "Hey, how's it going?"],
                ["", "[greetings and personal chat omitted]"],
                ["daniel", "So, the bug list you sent me yesterday has a few easy wins."],
            ] },
            { "t": "00:02:14", "lines": [
                ["ana", "We need a chat about the daily report."],
                ["Someone Else", "Sure."],
            ] },
        ])
    );
}

#[laravel::test]
async fn a_redaction_that_matches_nothing_is_a_warning() {
    let mut draft = Draft::from_file(fixture_path("standup-transcript/canvas.json"))
        .await
        .expect("the fixture reads");
    draft.document["sources"]["transcript"]["redact"] = json!([{ "from": "Sure.", "to": "Hey," }]);

    let validation = validate(&draft).await;

    assert!(validation.is_valid());
    assert_eq!(
        validation.warnings,
        ["redact: did not find \"Sure.\" … \"Hey,\" in the same block"]
    );
}

#[laravel::test]
async fn a_missing_transcript_file_is_an_error() {
    let mut document = standup();
    document["sources"] = json!({ "transcript": { "file": "sources/nothing.txt" } });

    let without_base_dir = validate(&Draft::new(document.clone())).await;
    let with_base_dir = validate(&Draft::new(document).with_base_dir(fixture_path("standup-transcript"))).await;

    assert_eq!(
        without_base_dir.errors,
        ["sources.transcript.file: \"sources/nothing.txt\" is relative and the document came without base_dir"]
    );
    assert!(
        with_base_dir.errors[0].starts_with("sources.transcript.file does not exist: "),
        "{:?}",
        with_base_dir.errors
    );
}

#[laravel::test]
async fn a_file_that_is_not_json_is_refused_with_its_path() {
    let error = Draft::from_file(fixture_path("standup-transcript/sources/transcript.txt"))
        .await
        .expect_err("a transcript isn't a canvas");

    assert!(error.to_string().contains("transcript.txt: invalid JSON"), "{error}");
}

#[laravel::test]
fn the_summary_comes_from_meta_and_people() {
    let summary = Summary::of(&standup());

    assert_eq!(summary.slug, "2026-12-01-standup");
    assert_eq!(summary.kind.as_deref(), Some("meeting"));
    assert_eq!(summary.tags, ["daily", "daily-report"]);
    assert_eq!(summary.frame_count, 6);
    assert_eq!(summary.action_count, 3);
    assert_eq!(
        serde_json::to_value(&summary.people).unwrap(),
        json!([
            { "id": "daniel", "name": "Daniel Reis", "color": "#3567d6" },
            { "id": "ana", "name": "Ana Souza", "color": "#e0569b" },
        ])
    );
}

#[laravel::test]
fn changes_compare_frames_by_id() {
    let before = standup();
    let mut after = standup();
    after["frames"][4]["title"] = json!("Risks of the week");
    after["frames"].as_array_mut().unwrap().remove(1);
    after["frames"]
        .as_array_mut()
        .unwrap()
        .push(json!({ "id": "new", "title": "New", "body": [{ "type": "text", "text": "Hi" }] }));

    let first = FrameChanges::between(None, &before);
    let second = FrameChanges::between(Some(&before), &after);

    assert_eq!(
        first.added,
        ["abertura", "quinta", "fila", "mensagem", "riscos", "acoes"]
    );
    assert_eq!(second.added, ["new"]);
    assert_eq!(second.removed, ["quinta"]);
    assert_eq!(second.changed, ["riscos"]);
}

#[laravel::test]
fn a_pin_labels_the_item_without_markdown() {
    let document = standup();

    let action = Pin::locate(&document, "/frames/5/body/0/items/2", None).unwrap();
    let chip = Pin::locate(&document, "/frames/2/body/0/items/1", Some("  ")).unwrap();
    let block = Pin::locate(&document, "/frames/3/body/0", None).unwrap();
    let frame = Pin::locate(&document, "/frames/0", None).unwrap();
    let chosen = Pin::locate(&document, "/frames/0", Some("**My** question")).unwrap();

    assert_eq!(action.frame_id, "acoes");
    assert_eq!(action.label, "Merge plan of the story branch");
    assert_eq!(action.item["due"], "this week");
    assert_eq!(chip.label, "ACM-1312");
    assert_eq!(block.label, "Message to the client");
    assert_eq!(frame.label, "Stand-up of 01/12");
    assert_eq!(chosen.label, "My question");
}

#[laravel::test]
fn a_pin_prefers_the_label_of_a_node_to_its_text() {
    let mut document = standup();
    document["frames"][4]["body"] = json!([{
        "type": "flow",
        "nodes": [{ "id": "hook", "label": "Bank webhook", "text": "Retries until it gets a 200" }],
        "edges": [],
    }]);

    let node = Pin::locate(&document, "/frames/4/body/0/nodes/0", None).unwrap();

    assert_eq!(node.label, "Bank webhook");
}

#[laravel::test]
fn a_pin_needs_an_anchor_inside_a_frame_that_resolves() {
    let document = standup();

    assert!(Pin::locate(&document, "/frames/99", None).is_none());
    assert!(Pin::locate(&document, "/frames/1/body/7", None).is_none());
    assert!(Pin::locate(&document, "/meta/title", None).is_none());
    assert!(Pin::locate(&document, "/frames/x", None).is_none());
    assert!(Pin::locate(&document, "", None).is_none());
}

#[laravel::test]
fn long_labels_stop_at_120_characters() {
    let mut document = standup();
    document["frames"][1]["body"][0]["items"][0]["text"] = json!("word ".repeat(40));

    let pin = Pin::locate(&document, "/frames/1/body/0/items/0", None).unwrap();

    assert_eq!(pin.label.chars().count(), 120);
    assert!(pin.label.ends_with('…'));
}

#[laravel::test]
fn plain_text_drops_the_mini_markdown() {
    assert_eq!(
        plain_text("**Bold**, `code`, ==high==, ~~old~~ and [label](https://x.dev) [not](link)"),
        "Bold, code, high, old and label [not](link)"
    );
}
