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
        validation.errors[0]
            .starts_with("$.frames[1].body[0]: type \"banana\" desconhecido. Conhecidos: kicker, text,"),
        "{:?}",
        validation.errors
    );
}

#[laravel::test]
async fn schema_errors_name_the_field_in_portuguese() {
    let mut document = standup();
    document["meta"]["date"] = json!("01/12/2026");
    document["meta"]["extra"] = json!(true);
    document["frames"][0].as_object_mut().unwrap().remove("id");
    document["layout"]["gap"] = json!(20);
    document["links"][0]["label"] = json!("um rótulo comprido demais pra caber no espaço");

    let errors = validate(&Draft::new(document)).await.errors;

    assert!(
        errors.contains(&"$.meta.date: não casa ^\\d{4}-\\d{2}-\\d{2}$".to_owned()),
        "{errors:?}"
    );
    assert!(
        errors.contains(&"$.meta: campo \"extra\" não existe no schema".to_owned()),
        "{errors:?}"
    );
    assert!(errors.contains(&"$.frames[0]: falta \"id\"".to_owned()), "{errors:?}");
    assert!(errors.contains(&"$.layout.gap: menor que 60".to_owned()), "{errors:?}");
    assert!(
        errors.contains(&"$.links[0].label: mais de 28 caracteres".to_owned()),
        "{errors:?}"
    );
}

#[laravel::test]
async fn a_wrong_type_and_an_unmatched_shape_are_reported() {
    let mut document = standup();
    document["frames"][0]["width"] = json!("larga");
    document["frames"][0]["band"] = json!(["red"]);

    let errors = validate(&Draft::new(document)).await.errors;

    assert!(
        errors.contains(&"$.frames[0].width: esperado integer, veio string".to_owned()),
        "{errors:?}"
    );
    assert!(
        errors.contains(&"$.frames[0].band: não casa nenhuma das formas aceitas".to_owned()),
        "{errors:?}"
    );
}

#[laravel::test]
async fn a_link_to_a_missing_frame_is_refused() {
    let mut document = standup();
    document["links"][0]["to"] = json!("nao-existe");

    let errors = validate(&Draft::new(document)).await.errors;

    assert_eq!(errors, ["links[0].to: quadro \"nao-existe\" não existe"]);
}

#[laravel::test]
async fn frame_references_are_checked_across_the_document() {
    let mut document = standup();
    document["frames"][1]["id"] = json!("abertura");
    document["tour"] = json!(["abertura", { "frame": "sumiu" }]);
    document["layout"]["rows"] = json!([
        ["abertura", "fila", "fila"],
        ["mensagem", "riscos", "acoes", "fantasma"]
    ]);

    let errors = validate(&Draft::new(document)).await.errors;

    assert_eq!(
        errors,
        [
            "ids de quadro repetidos: abertura",
            "tour[1]: quadro \"sumiu\" não existe",
            "layout.rows: quadro \"fantasma\" não existe",
            "layout.rows: quadro \"fila\" em duas linhas",
        ]
    );
}

#[laravel::test]
async fn a_frame_missing_from_the_rows_is_refused() {
    let mut document = standup();
    document["layout"]["rows"] = json!([["abertura", "quinta", "fila"], ["mensagem", "acoes"]]);

    let errors = validate(&Draft::new(document)).await.errors;

    assert_eq!(errors, ["layout.rows: quadro \"riscos\" fora de todas as linhas"]);
}

#[laravel::test]
async fn warnings_point_at_unknown_owners_dashes_and_a_second_actions_block() {
    let mut document = standup();
    document["frames"][2]["owner"] = json!("zeca");
    document["frames"][1]["title"] = json!("Quinta \u{2014} entrega");
    document["frames"][4]["body"]
        .as_array_mut()
        .unwrap()
        .push(json!({ "type": "actions", "owners": ["bia"], "items": [{ "owner": "bia", "text": "Outra" }] }));

    let validation = validate(&Draft::new(document)).await;

    assert!(validation.is_valid(), "{:?}", validation.errors);
    assert_eq!(
        validation.warnings,
        [
            "owner \"zeca\" não existe em people",
            "owner \"bia\" não existe em people",
            "1 travessão(ões) \"\u{2014}\" no texto: reescreva sem (WRITING.md)",
            "mais de um bloco actions: o progresso e o Copiar (.md) assumem um só",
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
                ["", "[saudações e conversa pessoal omitidas]"],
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
        ["redact: não achei \"Sure.\" … \"Hey,\" num mesmo bloco"]
    );
}

#[laravel::test]
async fn a_missing_transcript_file_is_an_error() {
    let mut document = standup();
    document["sources"] = json!({ "transcript": { "file": "sources/nada.txt" } });

    let without_base_dir = validate(&Draft::new(document.clone())).await;
    let with_base_dir = validate(&Draft::new(document).with_base_dir(fixture_path("standup-transcript"))).await;

    assert_eq!(
        without_base_dir.errors,
        ["sources.transcript.file: \"sources/nada.txt\" é relativo e o documento veio sem base_dir"]
    );
    assert!(
        with_base_dir.errors[0].starts_with("sources.transcript.file não existe: "),
        "{:?}",
        with_base_dir.errors
    );
}

#[laravel::test]
async fn a_file_that_is_not_json_is_refused_with_its_path() {
    let error = Draft::from_file(fixture_path("standup-transcript/sources/transcript.txt"))
        .await
        .expect_err("a transcript isn't a canvas");

    assert!(error.to_string().contains("transcript.txt: JSON inválido"), "{error}");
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
    after["frames"][4]["title"] = json!("Riscos da semana");
    after["frames"].as_array_mut().unwrap().remove(1);
    after["frames"]
        .as_array_mut()
        .unwrap()
        .push(json!({ "id": "novo", "title": "Novo", "body": [{ "type": "text", "text": "Oi" }] }));

    let first = FrameChanges::between(None, &before);
    let second = FrameChanges::between(Some(&before), &after);

    assert_eq!(
        first.added,
        ["abertura", "quinta", "fila", "mensagem", "riscos", "acoes"]
    );
    assert_eq!(second.added, ["novo"]);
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
    let chosen = Pin::locate(&document, "/frames/0", Some("**Minha** pergunta")).unwrap();

    assert_eq!(action.frame_id, "acoes");
    assert_eq!(action.label, "Merge plan da story branch");
    assert_eq!(action.item["due"], "semana");
    assert_eq!(chip.label, "ACM-1312");
    assert_eq!(block.label, "Texto pro cliente");
    assert_eq!(frame.label, "Stand-up de 01/12");
    assert_eq!(chosen.label, "Minha pergunta");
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
    document["frames"][1]["body"][0]["items"][0]["text"] = json!("palavra ".repeat(40));

    let pin = Pin::locate(&document, "/frames/1/body/0/items/0", None).unwrap();

    assert_eq!(pin.label.chars().count(), 120);
    assert!(pin.label.ends_with('…'));
}

#[laravel::test]
fn plain_text_drops_the_mini_markdown() {
    assert_eq!(
        plain_text("**Negrito**, `código`, ==alto==, ~~velho~~ e [rótulo](https://x.dev) [não](link)"),
        "Negrito, código, alto, velho e rótulo [não](link)"
    );
}
