---
id: SPC-01
title: Send a spec check
module: specs
roles: [Agent]
depends_on: [MCP-02]
---

## Why
The daemon never reads a repository. The agent reads the specs of one repo, checks the code, and sends the files and the coverage of each scenario and rule. The daemon must refuse a spec that breaks the format, so the review never shows a half-read spec, and must keep every check, so the coverage of each commit stays on record.

## Roles
| Role | Can | Cannot |
| --- | --- | --- |
| Agent | Send the specs and the coverage of a repo for a product of its team; validate them with a dry run | Store a check with errors; send a check to a product of another team |

## Rules
- **RN-01** `spec_check` takes the product slug, the repo, the commit, the files of the repo (`path`, `content`) and the coverage; the first check creates the product in the team of the caller, named by `product_name` or else by the slug.
- **RN-02** A spec folder is the folder of a `spec.md`, and it must also hold a `scenarios.feature`; `roles.md` is the file whose path ends in `docs/specs/roles.md`.
- **RN-03** A check with an error is refused with every error, each error names the file and the spec id, and nothing is stored.
- **RN-04** A warning does not refuse the check: fewer than 3 or more than 8 scenarios, a rule no scenario tags, a tag for a rule that does not exist, a `depends_on` id not in the check, and coverage for an anchor that does not exist.
- **RN-05** A check is never overwritten: each call adds one check for its repo, and the review shows the latest one.
- **RN-06** With `dry_run`, the check is validated and counted but nothing is stored, and the answer has no url.
- **RN-07** The answer has the product, the repo, the check id, the number of specs and scenarios, the warnings, the number of doubts and the absolute url of the review page of that repo.
- **RN-08** Each coverage item names an anchor (`SPC-01/S1` or `SPC-01/RN-01`) and a status `implemented`, `partial` or `missing`; another status refuses the check.
- **RN-09** A product and its checks belong to the team of the caller; for another team the product does not exist.

## Flow
### Flow
```mermaid
flowchart TD
  A["spec_check product, repo, commit, files, coverage"] --> P["Parse each spec.md, scenarios.feature and roles.md"]
  P --> E{"Any error?"}
  E -- yes --> R["Refused with errors, each with file and spec id. Nothing stored"]
  E -- no --> W["Collect warnings"]
  W --> D{"dry_run?"}
  D -- yes --> C["Counts and warnings, no url"]
  D -- no --> S["Product of the team, created on first use"]
  S --> K["New check: repo, commit, document, coverage, warnings"]
  K --> U["Counts, warnings, doubts and url of the review page"]
```

### Sequence
```mermaid
sequenceDiagram
  participant A as Agent
  participant M as MCP endpoint
  participant V as Spec parser
  participant DB as SQLite
  A->>M: spec_check product overthinking-canvas, repo canvas, 45 files
  M->>V: parse and validate the files
  V-->>M: 45 specs, 260 scenarios, 2 warnings
  M->>DB: find or create the product in the team
  M->>DB: insert the check
  M-->>A: check id, specs 45, scenarios 260, url /t/studio/specs/overthinking-canvas?repo=canvas
```

## Out of scope
- Reading the repository from the daemon.
- Deleting a check or a product.
