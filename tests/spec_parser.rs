mod common;

use app::models::{SpecCheck, SpecProduct};
use app::support::specs::{CoverageMap, SpecFile, parse, parse_coverage};
use common::repo_spec_files;
use laravel::db::Json;
use laravel::model::create;
use laravel::testing::prelude::*;

const FOLDER: &str = "docs/specs/2026_12_01_181406_test-a-thing";

const SPEC_MD: &str = r#"---
id: TST-01
title: Test a thing
module: tests
roles: [Member, Agent]
depends_on: []
---

## Why
A thing must be tested.
Twice.

## Roles
| Role | Can | Cannot |
| --- | --- | --- |
| Member | Read the thing; write the thing | Delete the thing |
| Agent | Read the thing | Nothing |

## Rules
- **RN-01** The thing is read.
- **RN-02** The thing is written.

## Flow
### Sequence
```mermaid
sequenceDiagram
  Member->>Thing: read
```

### State
```mermaid
stateDiagram-v2
  [*] --> read
```

## Out of scope
- Deleting the thing.
"#;

const FEATURE: &str = r#"@TST-01
Feature: Test a thing
    In order to trust the thing
    As a Member
    I want to read and write it

    Background:
        Given the thing "alpha" exists

    @S1 @RN-01
    Scenario: Read the thing
        When Ana reads "alpha"
        Then Ana sees "alpha"

    @S2 @RN-02 @v1
    Scenario: Write the thing
        When Ana writes "beta"
        And Ana saves
        Then the thing is "beta"

    @S3 @RN-01 @RN-02
    Scenario Outline: Read what was written
        When Ana writes "<value>"
        Then Ana reads "<value>"

        Examples:
            | value |
            | gamma |
"#;

const ROLES_MD: &str = r#"# Roles

| Role | Who | How it is identified |
| --- | --- | --- |
| Member | A person in a team | Session |
| Agent | Claude Code | Bearer token |
"#;

fn file(path: &str, content: &str) -> SpecFile {
    SpecFile {
        path: path.to_owned(),
        content: content.to_owned(),
    }
}

fn files(spec_md: &str, feature: &str) -> Vec<SpecFile> {
    vec![
        file("docs/specs/roles.md", ROLES_MD),
        file(&format!("{FOLDER}/spec.md"), spec_md),
        file(&format!("{FOLDER}/scenarios.feature"), feature),
    ]
}

fn errors_of(spec_md: &str, feature: &str) -> Vec<String> {
    parse(&files(spec_md, feature), &CoverageMap::new()).errors
}

fn assert_has(messages: &[String], expected: &str) {
    assert!(
        messages.iter().any(|message| message.contains(expected)),
        "no message contains {expected:?}: {messages:#?}"
    );
}

#[laravel::test]
async fn every_spec_of_this_repository_parses_without_errors() {
    let parsed = parse(&repo_spec_files(), &CoverageMap::new());

    assert_eq!(parsed.errors, Vec::<String>::new());
    assert!(parsed.document.specs.len() >= 45, "{}", parsed.document.specs.len());
    assert_eq!(parsed.document.roles.len(), 6);
    assert!(parsed.document.roles_md.is_some());
    let ids: Vec<&str> = parsed.document.specs.iter().map(|spec| spec.id.as_str()).collect();
    let mut sorted = ids.clone();
    sorted.sort();
    assert_eq!(ids, sorted);
    assert!(parsed.document.specs.iter().all(|spec| !spec.diagrams.is_empty()));
    assert!(parsed.document.specs.iter().all(|spec| spec.story.is_some()));
    assert!(parsed.document.scenario_count() > 200);
}

#[laravel::test]
async fn a_spec_keeps_every_part_of_its_files() {
    let parsed = parse(&files(SPEC_MD, FEATURE), &CoverageMap::new());
    assert_eq!(parsed.errors, Vec::<String>::new());
    assert_eq!(parsed.warnings, Vec::<String>::new());

    let spec = serde_json::to_value(&parsed.document.specs[0]).unwrap();
    assert_eq!(spec["id"], "TST-01");
    assert_eq!(spec["title"], "Test a thing");
    assert_eq!(spec["module"], "tests");
    assert_eq!(spec["folder"], FOLDER);
    assert_eq!(spec["created_at"], "2026-12-01T18:14:06");
    assert_eq!(spec["history"], json!([]));
    assert_eq!(spec["roles"], json!(["Member", "Agent"]));
    assert_eq!(spec["depends_on"], json!([]));
    assert_eq!(spec["why"], "A thing must be tested.\nTwice.");
    assert_eq!(
        spec["role_table"][0],
        json!({ "name": "Member", "can": ["Read the thing", "write the thing"], "cannot": ["Delete the thing"] })
    );
    assert_eq!(
        spec["rules"][1],
        json!({ "id": "RN-02", "text": "The thing is written." })
    );
    assert_eq!(
        spec["diagrams"],
        json!([
            { "kind": "Sequence", "source": "sequenceDiagram\n  Member->>Thing: read" },
            { "kind": "State", "source": "stateDiagram-v2\n  [*] --> read" },
        ])
    );
    assert_eq!(spec["out_of_scope"], json!(["Deleting the thing."]));
    assert_eq!(
        spec["story"],
        json!({ "in_order_to": "trust the thing", "as_a": "Member", "i_want": "to read and write it" })
    );
    assert_eq!(
        spec["background"],
        json!([{ "keyword": "Given", "text": "the thing \"alpha\" exists" }])
    );
    assert_eq!(
        spec["scenarios"][1],
        json!({
            "id": "S2",
            "title": "Write the thing",
            "rules": ["RN-02"],
            "tags": ["@v1"],
            "steps": [
                { "keyword": "When", "text": "Ana writes \"beta\"" },
                { "keyword": "And", "text": "Ana saves" },
                { "keyword": "Then", "text": "the thing is \"beta\"" },
            ],
        })
    );
    assert_eq!(
        spec["scenarios"][2]["steps"][2],
        json!({ "keyword": "Examples", "text": "| value |\n| gamma |" })
    );
    assert_eq!(spec["files"], json!({ "spec_md": SPEC_MD, "feature": FEATURE }));
    assert_eq!(
        serde_json::to_value(&parsed.document.roles[1]).unwrap(),
        json!({ "name": "Agent", "who": "Claude Code", "identified_by": "Bearer token" })
    );
    assert_eq!(parsed.document.roles_md.as_deref(), Some(ROLES_MD));
}

#[laravel::test]
async fn a_folder_needs_both_files() {
    let only_spec = vec![file(&format!("{FOLDER}/spec.md"), SPEC_MD)];
    let only_feature = vec![file(&format!("{FOLDER}/scenarios.feature"), FEATURE)];

    for files in [only_spec, only_feature] {
        let parsed = parse(&files, &CoverageMap::new());
        assert_eq!(
            parsed.errors,
            [format!(
                "{FOLDER} (TST-01): the folder needs both spec.md and scenarios.feature"
            )]
        );
    }
    assert_has(
        &parse(&[file("README.md", "# hi")], &CoverageMap::new()).errors,
        "the files have no spec.md",
    );
}

#[laravel::test]
async fn the_frontmatter_must_have_every_field() {
    let without_frontmatter = SPEC_MD.replacen("---\n", "", 1).replacen("---\n", "", 1);
    assert_has(
        &errors_of(&without_frontmatter, FEATURE),
        &format!("{FOLDER}/spec.md (TST-01): has no frontmatter"),
    );

    let without_module = SPEC_MD.replace("module: tests\n", "");
    assert_eq!(
        errors_of(&without_module, FEATURE),
        [format!("{FOLDER}/spec.md (TST-01): the frontmatter has no \"module\"")]
    );

    let roles_not_a_list = SPEC_MD.replace("roles: [Member, Agent]", "roles: Member");
    assert_has(
        &errors_of(&roles_not_a_list, FEATURE),
        "the frontmatter field \"roles\" must be a list",
    );
}

#[laravel::test]
async fn sections_must_all_be_there_in_order() {
    let without_rules = SPEC_MD.replace("## Rules\n", "");
    let errors = errors_of(&without_rules, FEATURE);
    assert_has(
        &errors,
        &format!("{FOLDER}/spec.md (TST-01): has no section \"## Rules\""),
    );

    let swapped = SPEC_MD
        .replace("## Why", "## Placeholder")
        .replace("## Roles", "## Why")
        .replace("## Placeholder", "## Roles");
    assert_has(
        &errors_of(&swapped, FEATURE),
        "has its sections in the wrong order (Roles, Why, Rules, Flow, Out of scope)",
    );

    let unknown = SPEC_MD.replace("## Out of scope", "## Notes");
    assert_has(&errors_of(&unknown, FEATURE), "has the unknown section \"## Notes\"");

    let without_out_of_scope = &SPEC_MD[..SPEC_MD.find("## Out of scope").unwrap()];
    assert_eq!(errors_of(without_out_of_scope, FEATURE), Vec::<String>::new());
}

#[laravel::test]
async fn a_spec_needs_a_mermaid_diagram_and_well_formed_rules() {
    let without_diagrams = SPEC_MD.replace("```mermaid", "```text");
    assert_has(
        &errors_of(&without_diagrams, FEATURE),
        &format!("{FOLDER}/spec.md (TST-01): has no mermaid diagram"),
    );

    let loose_rule = SPEC_MD.replace("- **RN-02** The thing is written.", "- RN-02 The thing is written.");
    assert_has(
        &errors_of(&loose_rule, FEATURE),
        "has a rule that is not \"- **RN-NN** text\"",
    );
}

#[laravel::test]
async fn a_spec_id_is_used_once() {
    let mut files = files(SPEC_MD, FEATURE);
    files.push(file("docs/specs/test-again/spec.md", SPEC_MD));
    files.push(file("docs/specs/test-again/scenarios.feature", FEATURE));

    let parsed = parse(&files, &CoverageMap::new());

    assert_eq!(
        parsed.errors,
        [format!(
            "docs/specs/test-again/spec.md (TST-01): the id is also used by {FOLDER}/spec.md"
        )]
    );
}

#[laravel::test]
async fn the_feature_must_open_with_the_spec_id_and_use_each_scenario_tag_once() {
    let wrong_tag = FEATURE.replacen("@TST-01", "@TST-02", 1);
    assert_eq!(
        errors_of(SPEC_MD, &wrong_tag),
        [format!(
            "{FOLDER}/scenarios.feature (TST-01): the first tag must be @TST-01, above Feature:"
        )]
    );

    let duplicate = FEATURE.replace("@S2 @RN-02", "@S1 @RN-02");
    assert_eq!(
        errors_of(SPEC_MD, &duplicate),
        [format!(
            "{FOLDER}/scenarios.feature (TST-01): has @S1 on more than one scenario: each @S<n> is used once"
        )]
    );

    let untagged = FEATURE.replace("@S3 @RN-01 @RN-02", "@RN-01 @RN-02");
    assert_has(
        &errors_of(SPEC_MD, &untagged),
        "the scenario \"Read what was written\" has no @S<n> tag",
    );
}

#[laravel::test]
async fn a_role_must_be_in_roles_md_when_it_is_sent() {
    let guest = SPEC_MD.replace("roles: [Member, Agent]", "roles: [Member, Guest]");

    assert_eq!(
        errors_of(&guest, FEATURE),
        [format!(
            "{FOLDER}/spec.md (TST-01): the role \"Guest\" is not in roles.md (Member, Agent)"
        )]
    );

    let without_roles_md: Vec<SpecFile> = files(&guest, FEATURE).into_iter().skip(1).collect();
    assert_eq!(
        parse(&without_roles_md, &CoverageMap::new()).errors,
        Vec::<String>::new()
    );
}

#[laravel::test]
async fn warnings_name_the_file_and_the_spec() {
    let spec_md = SPEC_MD.replace("depends_on: []", "depends_on: [ZZZ-09]").replace(
        "- **RN-02** The thing is written.",
        "- **RN-02** The thing is written.\n- **RN-03** Nobody tags this.",
    );
    let feature = FEATURE.replace("@S2 @RN-02 @v1", "@S2 @RN-02 @RN-07");
    let coverage = parse_coverage(Some(&json!([
        { "anchor": "TST-01/S1", "status": "implemented" },
        { "anchor": "TST-01/RN-02", "status": "partial" },
        { "anchor": "TST-01/S99", "status": "missing" },
    ])))
    .unwrap();

    let parsed = parse(&files(&spec_md, &feature), &coverage);

    assert_eq!(parsed.errors, Vec::<String>::new());
    assert_eq!(
        parsed.warnings,
        [
            format!("{FOLDER}/spec.md (TST-01): no scenario tags RN-03"),
            format!("{FOLDER}/scenarios.feature (TST-01): @S2 tags @RN-07, which is not a rule of the spec"),
            format!("{FOLDER}/spec.md (TST-01): depends_on ZZZ-09, which is not in this check"),
            "coverage (TST-01): the anchor TST-01/S99 does not exist in the specs".to_owned(),
        ]
    );

    let two_scenarios = &FEATURE[..FEATURE.find("    @S3").unwrap()];
    let parsed = parse(&files(SPEC_MD, two_scenarios), &CoverageMap::new());
    assert_eq!(
        parsed.warnings,
        [format!(
            "{FOLDER}/scenarios.feature (TST-01): has 2 scenarios; write 3 to 8, or split the spec"
        )]
    );
}

fn parse_in(folder: &str, spec_md: &str) -> app::support::specs::Parsed {
    let files = vec![
        file("docs/specs/roles.md", ROLES_MD),
        file(&format!("{folder}/spec.md"), spec_md),
        file(&format!("{folder}/scenarios.feature"), FEATURE),
    ];

    parse(&files, &CoverageMap::new())
}

#[laravel::test]
async fn the_folder_name_carries_the_date_of_the_spec() {
    let undated = parse_in("docs/specs/test-a-thing", SPEC_MD);
    assert_eq!(undated.errors, Vec::<String>::new());
    assert_eq!(undated.document.specs[0].created_at, None);
    assert_eq!(
        undated.warnings,
        ["docs/specs/test-a-thing (TST-01): the folder has no date prefix: name it YYYY_MM_DD_HHMMSS_<feature>"]
    );

    let nested = parse_in("app-modules/tests/docs/specs/2024_02_29_235959_test-a-thing", SPEC_MD);
    assert_eq!(nested.errors, Vec::<String>::new());
    assert_eq!(
        nested.document.specs[0].created_at.as_deref(),
        Some("2024-02-29T23:59:59")
    );

    for folder in [
        "docs/specs/2026_13_40_000000_test-a-thing",
        "docs/specs/2026_02_29_000000_test-a-thing",
        "docs/specs/2026_12_01_246000_test-a-thing",
        "docs/specs/2026_12_01_test-a-thing",
    ] {
        let parsed = parse_in(folder, SPEC_MD);
        assert_eq!(
            parsed.errors,
            [format!(
                "{folder} (TST-01): the folder date is not a real date: name it YYYY_MM_DD_HHMMSS_<feature>"
            )]
        );
    }
}

#[laravel::test]
async fn the_history_lists_each_change_in_date_order() {
    let history =
        "\n## History\n\n- **2026-12-01 18:14** Created. S1-S3.\n- **2026-12-02 09:57** Reads twice (RN-01, S2).\n";
    let parsed = parse_in(FOLDER, &format!("{SPEC_MD}{history}"));

    assert_eq!(parsed.errors, Vec::<String>::new());
    assert_eq!(parsed.warnings, Vec::<String>::new());
    assert_eq!(
        serde_json::to_value(&parsed.document.specs[0].history).unwrap(),
        json!([
            { "at": "2026-12-01T18:14", "text": "Created. S1-S3.", "refs": ["S1", "S2", "S3"] },
            { "at": "2026-12-02T09:57", "text": "Reads twice (RN-01, S2).", "refs": ["RN-01", "S2"] },
        ])
    );

    let out_of_order = "\n## History\n\n- **2026-12-03** Created.\n- **2026-12-02** Changed.\n";
    assert_has(
        &parse_in(FOLDER, &format!("{SPEC_MD}{out_of_order}")).errors,
        "has the history line 2026-12-02 after a later one",
    );

    let before_folder = "\n## History\n\n- **2026-11-30** Created.\n";
    assert_has(
        &parse_in(FOLDER, &format!("{SPEC_MD}{before_folder}")).errors,
        "the history line 2026-11-30 is before the folder date 2026-12-01T18:14:06",
    );

    let not_a_date = "\n## History\n\n- **2026-02-30** Created.\n- Changed later.\n";
    let errors = parse_in(FOLDER, &format!("{SPEC_MD}{not_a_date}")).errors;
    assert_has(&errors, "has a history line that is not");
    assert_eq!(errors.len(), 2, "{errors:#?}");

    let removed = "\n## History\n\n- **2026-12-01** Created.\n- **2026-12-04** Dropped S9.\n";
    assert_eq!(
        parse_in(FOLDER, &format!("{SPEC_MD}{removed}")).warnings,
        [format!(
            "{FOLDER}/spec.md (TST-01): the history line 2026-12-04 cites S9, which the spec no longer has"
        )]
    );

    let history_first = SPEC_MD.replace(
        "## Out of scope",
        "## History\n- **2026-12-01** Created.\n\n## Out of scope",
    );
    assert_has(
        &parse_in(FOLDER, &history_first).errors,
        "has its sections in the wrong order",
    );
}

#[laravel::test]
async fn coverage_reads_evidence_and_refuses_an_unknown_status() {
    let coverage = parse_coverage(Some(&json!([
        {
            "anchor": "TST-01/S1",
            "status": "partial",
            "evidence": [
                { "path": "src/thing.rs", "line": 12, "snippet": { "start": 10, "lines": ["fn read() {", "}"] } },
                { "path": "tests/thing.rs" },
            ],
            "note": "reads only one",
        },
    ])))
    .unwrap();
    assert_eq!(
        serde_json::to_value(&coverage).unwrap(),
        json!({
            "TST-01/S1": {
                "status": "partial",
                "evidence": [
                    { "path": "src/thing.rs", "line": 12, "snippet": { "start": 10, "lines": ["fn read() {", "}"] } },
                    { "path": "tests/thing.rs", "line": null, "snippet": null },
                ],
                "note": "reads only one",
            },
        })
    );

    let refused = parse_coverage(Some(&json!([
        { "anchor": "TST-01/S1", "status": "done" },
        { "status": "missing" },
    ])))
    .unwrap_err();
    assert_eq!(
        refused,
        [
            "coverage 0: TST-01/S1 has the status \"done\": the status must be implemented, partial or missing",
            "coverage 1: has no anchor such as CNV-01/S1 or CNV-01/RN-01",
        ]
    );
}

#[laravel::test]
async fn a_check_stores_the_parsed_document_and_coverage(_app: Application) -> laravel::Result<()> {
    let coverage = parse_coverage(Some(&json!([{ "anchor": "TST-01/S1", "status": "implemented" }]))).unwrap();
    let parsed = parse(&files(SPEC_MD, FEATURE), &coverage);
    let product = SpecProduct::factory().create().await?;

    let check = create!(SpecCheck {
        spec_product_id: product.id,
        repo: "canvas",
        commit: "234d646",
        document: Json(parsed.document.clone()),
        coverage: Json(coverage.clone()),
        warnings: Json(parsed.warnings.clone()),
    })
    .await?;

    let stored = SpecCheck::find_or_fail(check.id).await?;
    assert_eq!(stored.document.0, parsed.document);
    assert_eq!(stored.coverage.0, coverage);
    assert_eq!(stored.commit, "234d646");
    assert_eq!(product.latest_checks().await?.len(), 1);

    Ok(())
}
