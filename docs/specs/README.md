# Specs

A spec says what the product does, one feature at a time. It sits next to the other module docs:

| File | Answers |
| --- | --- |
| `CONTEXT.md` | Which words we use |
| `docs/architecture.md` | How the module works |
| `docs/adr/NNNN-*.md` | Why we decided something |
| `docs/specs/<feature>/` | What the product does |

## Where specs live

Specs live under the module root, in `<module-root>/docs/specs/<feature>/`. The module root is the folder with the `composer.json` or the `Cargo.toml`.

```text
LARAVEL                                    RUST (workspace)
docs/specs/roles.md                        docs/specs/roles.md
app-modules/                               crates/
  checkout/                                  checkout/
    composer.json                              Cargo.toml
    docs/specs/                                docs/specs/
      reserve-tickets/                           reserve-tickets/
        spec.md                                    spec.md
        scenarios.feature                          scenarios.feature
```

This repository is one crate, so its module root is the repository root: `docs/specs/<feature>/`. The `module` field of each spec groups them.

Discovery is one glob: `**/docs/specs/*/spec.md`, without `vendor/`, `target/` and `node_modules/`.

## Size

One spec is one feature: one capability a user can see, small enough for one review. Write 3 to 8 scenarios. If a feature needs more, split it in two specs.

A task is not a spec. Tasks come from the review: a scenario marked In that the code does not do becomes an issue that cites `CNV-01/S4`.

## spec.md

The sections are fixed and in this order. `Out of scope` is optional.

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
````

- `id` is `<PREFIX>-<NN>`. It does not change when the folder is renamed. It is unique in the repository.
- `roles` uses only names from `docs/specs/roles.md`.
- `depends_on` lists the ids of other specs this one needs.
- Each `###` under `## Flow` is one diagram: `Flow`, `Sequence`, `State` or `Entities`. Write at least one.
- A rule is one line: `- **RN-NN** <one sentence>`.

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
