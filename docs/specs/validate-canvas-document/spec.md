---
id: CNV-02
title: Validate a canvas document
module: canvases
roles: [Agent]
depends_on: []
---

## Why
The agent must never hand the user a broken canvas. A validator that runs before the publish gives the agent each error with the path of the field, so the agent fixes the draft on its own and the user never sees the error.

## Roles
| Role | Can | Cannot |
| --- | --- | --- |
| Agent | Validate a document from a path or inline, as often as it wants | Store anything through validation |

## Rules
- **RN-01** Validation never writes to the database.
- **RN-02** The schema check runs first, and each error starts with the path of the field, such as `$.meta.date`.
- **RN-03** An unknown block type names the known block types in the error.
- **RN-04** The reference check runs only when the schema passes: repeated frame ids, and links, tour stops and layout rows that name a missing frame, are errors.
- **RN-05** The transcript file resolves from the folder of the canvas.json, or from `base_dir`, and a file that does not exist is an error with its path.
- **RN-06** Warnings never block a publish: an owner not in people, a status not in statuses, an em dash, a second actions block, an image without size, and a redaction that matched nothing.
- **RN-07** When the key already exists in the team, the answer warns which version a publish would create.

## Flow
### Flow
```mermaid
flowchart TD
  start["draft: path or document"] --> schema["schema check"]
  schema -->|errors| refused["ok false, errors with field paths"]
  schema -->|pass| refs["reference check: frame ids, links, tour, layout.rows, block ids"]
  refs -->|errors| refused
  refs -->|pass| transcript["load transcript: file, base_dir or inline text"]
  transcript -->|missing or unreadable| refused
  transcript -->|ok or none| warnings["collect warnings"]
  warnings --> exists{"key exists in team?"}
  exists -->|yes| warn["add warning: publishing creates vN+1"]
  exists -->|no| ok["ok true, errors empty, warnings"]
  warn --> ok
```

## Out of scope
- The shape of each block. The schema in `resources/canvas/schema.json` is the contract.
- Translation coverage and `missing_translations`.
- The block catalog (`canvas_catalog`).
