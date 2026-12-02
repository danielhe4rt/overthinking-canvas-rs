mod common;

use app::actions::canvases::{Draft, validate};
use app::support::canvas::translatable_pointers;
use common::standup;
use laravel::testing::prelude::*;
use serde_json::Value;

fn with_flow() -> Value {
    let mut document = standup();
    document["frames"][4]["body"] = json!([{
        "type": "flow",
        "direction": "LR",
        "nodes": [
            { "id": "push", "label": "Push no relógio", "text": "`time_hour` obrigatório", "tone": "crit" },
            { "id": "done", "label": "#1208", "detail": { "body": "Entra **primeiro**.", "refs": "#1208" } },
        ],
        "edges": [{ "from": "push", "to": "done", "label": "depois" }],
    }]);
    document
}

fn translate_everything(document: &mut Value) {
    let texts: serde_json::Map<String, Value> = translatable_pointers(document)
        .into_iter()
        .map(|pointer| {
            let text = document.pointer(&pointer).unwrap().clone();
            (pointer, text)
        })
        .collect();
    document["translations"] = json!({ "en": texts });
}

#[laravel::test]
fn ids_dates_enums_and_code_tokens_are_not_text_to_translate() {
    let pointers = translatable_pointers(&with_flow());

    assert!(pointers.contains(&"/frames/4/body/0/nodes/0/label".to_owned()));
    assert!(pointers.contains(&"/frames/4/body/0/nodes/0/text".to_owned()));
    assert!(pointers.contains(&"/frames/4/body/0/nodes/1/detail/body".to_owned()));
    assert!(pointers.contains(&"/frames/4/body/0/edges/0/label".to_owned()));
    assert!(pointers.contains(&"/meta/title".to_owned()));
    for kept in [
        "nodes/0/id",
        "nodes/0/tone",
        "nodes/1/label",
        "nodes/1/detail/refs",
        "direction",
        "type",
    ] {
        let pointer = format!("/frames/4/body/0/{kept}");
        assert!(!pointers.contains(&pointer), "{pointer} is not text");
    }
}

#[laravel::test]
async fn a_full_translation_validates_without_warnings() {
    let mut document = with_flow();
    translate_everything(&mut document);

    let validation = validate(&Draft::new(document)).await;

    assert_eq!(validation.errors, Vec::<String>::new());
    assert_eq!(validation.warnings, Vec::<String>::new());
}

#[laravel::test]
async fn a_partial_translation_reports_its_coverage() {
    let mut document = with_flow();
    translate_everything(&mut document);
    let total = document["translations"]["en"].as_object().unwrap().len();
    document["translations"]["en"]
        .as_object_mut()
        .unwrap()
        .remove("/frames/4/body/0/nodes/0/label");

    let validation = validate(&Draft::new(document)).await;

    assert_eq!(validation.errors, Vec::<String>::new());
    assert_eq!(
        validation.warnings,
        vec![format!(
            "translations.en: {} of {total} texts translated; they show in pt: /frames/4/body/0/nodes/0/label",
            total - 1
        )]
    );
}

#[laravel::test]
async fn a_translation_must_point_to_a_text_in_another_language() {
    let mut document = with_flow();
    document["translations"] = json!({
        "en": {
            "/frames/4/body/0/nodes/0/id": "push",
            "/frames/4/body/0/nodes/9/label": "Ghost",
            "/people/daniel/color": "blue",
        },
        "pt": { "/frames/4/body/0/nodes/0/label": "Push no relógio" },
    });

    let validation = validate(&Draft::new(document)).await;

    assert_eq!(validation.errors.len(), 4, "{:?}", validation.errors);
    assert!(
        validation
            .errors
            .iter()
            .any(|e| e.contains("translations.pt: pt is already the language"))
    );
    for pointer in ["/frames/4/body/0/nodes/9/label", "/people/daniel/color"] {
        assert!(validation.errors.iter().any(|e| e.contains(pointer)), "{pointer}");
    }
}

#[laravel::test]
fn status_labels_roles_and_link_labels_are_text_too() {
    let mut document = with_flow();
    document["statuses"] = json!({ "draft": { "label": "rascunho", "tone": "warn", "text": "PR aberto" } });
    document["frames"][4]["body"] = json!([{
        "type": "table",
        "columns": ["PR", "Delete"],
        "rows": [["#1208", { "status": { "label": "ligado", "tone": "ok" } }, { "status": "draft" }]],
    }]);

    let pointers = translatable_pointers(&document);

    assert!(pointers.contains(&"/links/0/label".to_owned()));
    assert!(pointers.contains(&"/statuses/draft/label".to_owned()));
    assert!(pointers.contains(&"/statuses/draft/text".to_owned()));
    assert!(pointers.contains(&"/frames/4/body/0/rows/0/1/status/label".to_owned()));
    assert!(!pointers.contains(&"/frames/4/body/0/rows/0/2/status".to_owned()));
    assert!(!pointers.contains(&"/frames/4/body/0/rows/0/1/status/tone".to_owned()));
}

#[laravel::test]
async fn a_name_can_be_translated_without_counting_toward_coverage() {
    let mut document = with_flow();
    translate_everything(&mut document);
    document["translations"]["en"]["/people/daniel/full"] = json!("Daniel, the reviewer");

    let validation = validate(&Draft::new(document.clone())).await;

    assert_eq!(validation.errors, Vec::<String>::new());
    assert_eq!(validation.warnings, Vec::<String>::new());
    assert!(!translatable_pointers(&document).contains(&"/people/daniel/full".to_owned()));
}
