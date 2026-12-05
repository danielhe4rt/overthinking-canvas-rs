---
id: SPC-03
title: Freeze the scope and read it back
module: specs
roles: [Member, Agent]
depends_on: [SPC-02]
---

## Why
A verdict on the page is not yet the scope. Freezing turns the verdicts into tags for one release, so the agent can write them into each `scenarios.feature` and the scope gets git history. A freeze with an open doubt would ship a decision nobody made, so the freeze waits until every doubt has a verdict.

## Roles
| Role | Can | Cannot |
| --- | --- | --- |
| Member | Freeze the scope of a product of their team for a release | Freeze while a doubt exists; freeze a product of another team |
| Agent | Read the last freeze and the paths of the feature files of each repo | Freeze the scope |

## Rules
- **RN-01** A freeze names a release `v<n>`, such as `v1`; another name is refused with an error on `release`.
- **RN-02** While any decision of the product is a Doubt, the freeze is refused with an error on `release`, and nothing is stored.
- **RN-03** A freeze stores a tag for every scenario with a verdict: `@<release>` for In, `@backlog` or `@discard` for Out; a scenario without a verdict gets no tag.
- **RN-04** A freeze never changes an earlier one, and the latest freeze is the scope.
- **RN-05** After a freeze the page goes back with the toast `Scope v1 frozen`.
- **RN-06** `spec_scope` returns the latest freeze (`release`, `created_at`, `tags` of `anchor` and `tag`), or a null freeze, and per repo the path of the `scenarios.feature` of each spec in its latest check.

## Flow
### Flow
```mermaid
flowchart TD
  F["POST freezes release v1"] --> N{"Release is v plus a number?"}
  N -- no --> E1["422, error on release"]
  N -- yes --> D{"Any Doubt?"}
  D -- yes --> E2["422, error on release. Nothing stored"]
  D -- no --> T["Tags: In is @v1, Out is @backlog or @discard"]
  T --> S["New freeze row"]
  S --> B["Redirect back, toast Scope v1 frozen"]
  S --> Q["spec_scope returns the latest freeze"]
  Q --> G["Agent writes the tags into each scenarios.feature and commits"]
```

### Sequence
```mermaid
sequenceDiagram
  participant A as Agent
  participant M as MCP endpoint
  participant DB as SQLite
  A->>M: spec_scope product overthinking-canvas
  M->>DB: latest freeze of the product
  M->>DB: latest check of each repo
  M-->>A: release v1, tags CNV-01/S1 @v1 and CNV-07/S8 @backlog, feature paths per repo
  A->>A: write the tags above each scenario and commit
```

## Out of scope
- Writing the tags into the repository; the agent does it.
- Undoing a freeze.
