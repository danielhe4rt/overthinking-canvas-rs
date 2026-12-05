# Specs

A spec says what the product does, one feature at a time. It sits next to the other module docs:

| File | Answers |
| --- | --- |
| `CONTEXT.md` | Which words we use |
| `docs/architecture.md` | How the module works |
| `docs/adr/NNNN-*.md` | Why we decided something |
| `docs/specs/<date>_<feature>/` | What the product does, and since when |

## Where specs live

Specs live under the module root, in `<module-root>/docs/specs/<date>_<feature>/`. The module root is the folder with the `composer.json` or the `Cargo.toml`.

```text
LARAVEL                                    RUST (workspace)
docs/specs/roles.md                        docs/specs/roles.md
app-modules/                               crates/
  checkout/                                  checkout/
    composer.json                              Cargo.toml
    docs/specs/                                docs/specs/
      2026_11_20_143000_reserve-tickets/         2026_11_20_143000_reserve-tickets/
        spec.md                                    spec.md
        scenarios.feature                          scenarios.feature
```

This repository is one crate, so its module root is the repository root: `docs/specs/<date>_<feature>/`. The `module` field of each spec groups them.

### Folder name

A spec folder starts with the date and time the spec was created, as a Laravel migration does: `YYYY_MM_DD_HHMMSS_<feature>`. `ls` lists the specs in the order the product got them, and the spec review draws its timeline from it.

```bash
mkdir "docs/specs/$(date +%Y_%m_%d_%H%M%S)_reserve-tickets"
```

- Use the local time of the moment you write the spec. When a spec documents a feature that already exists, use the date of the commit that shipped it.
- The date never changes after that. A change to the spec goes into `## History`.
- A folder without the date is a warning, so a repository can adopt the standard one module at a time. A date that does not exist (`2026_02_30_…`) is an error.

Discovery is one glob: `**/docs/specs/*/spec.md`, without `vendor/`, `target/` and `node_modules/`.

## Size

One spec is one feature: one capability a user can see, small enough for one review. Write 3 to 8 scenarios. If a feature needs more, split it in two specs.

A task is not a spec. Tasks come from the review: a scenario marked In that the code does not do becomes an issue that cites `CNV-01/S4`.

## spec.md

The sections are fixed and in this order. `Out of scope` and `History` are optional.

````markdown
---
id: CNV-01
title: Publish a canvas version
module: canvases
roles: [Agent, Member]
depends_on: [MCP-01]
---

## Why
Two or three sentences. The problem this feature solves, and what goes wrong without it.

## Roles
| Role | Can | Cannot |
| --- | --- | --- |
| Agent | Publish a document for its team | Publish to another team |

## Rules
- **RN-01** Publishing the same date and slug creates a new version.
- **RN-02** A version is never overwritten.

## Flow
### Sequence
```mermaid
sequenceDiagram
  ...
```

## Out of scope
- Deleting a version.

## History
- **2026-11-20 14:30** Created.
- **2026-12-02 09:57** A publish with an old base_version is refused. S6, RN-04.
````

- `id` is `<PREFIX>-<NN>`. It does not change when the folder is renamed. It is unique in the repository.
- `roles` uses only names from `docs/specs/roles.md`.
- `depends_on` lists the ids of other specs this one needs.
- Each `###` under `## Flow` is one diagram: `Flow`, `Sequence`, `State` or `Entities`. Write at least one.
- A rule is one line: `- **RN-NN** <one sentence>`.
- A history line is `- **YYYY-MM-DD** <text>` or `- **YYYY-MM-DD HH:MM** <text>`, oldest first. End it with the `S<n>` and `RN-NN` it changed (`S1-S3` is a range). The first line is the creation. Add a line when a scenario or a rule is added, removed or changed, not for a typo. A line that cites an id the spec no longer has is a warning, because a removed scenario can still be named.

## scenarios.feature

Plain Gherkin. Tags make each scenario a stable anchor and link it to its rules.

```gherkin
@CNV-01
Feature: Publish a canvas version
    In order to keep every change of a canvas
    As an Agent
    I want each publish to add a version

    @S1 @RN-01
    Scenario: Publish the same slug again
        Given the canvas "2026-12-05-standup" has version 2
        When the agent publishes the same date and slug
        Then the canvas has version 3
        And version 2 is unchanged
```

- The first tag of the feature is the spec id.
- Each scenario has `@S<n>` and the `@RN-NN` tags of the rules it proves. Do not reuse an `@S<n>` after you delete a scenario.
- Use concrete data: names, numbers, slugs.
- The anchor of a scenario is `<spec id>/<scenario tag>`, for example `CNV-01/S1`.

### Reserved tags

The scope review writes these tags. Do not write them by hand.

| Tag | Meaning |
| --- | --- |
| `@v1` (any `@v<n>`) | The scenario enters that release |
| `@backlog` | Out of the release, kept for later |
| `@discard` | Out, and not planned |

## Writing

English, short sentences, present tense, one idea per sentence. No em dash, no emoji, no client names.
