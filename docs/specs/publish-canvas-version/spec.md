---
id: CNV-01
title: Publish a canvas version
module: canvases
roles: [Agent, Member]
depends_on: [CNV-02]
---

## Why
The agent delivers a canvas as one JSON document, and the team must never lose what it produced. Without versions, a new publish would replace the old canvas, and a question pinned to an item would lose the document it was asked on.

## Roles
| Role | Can | Cannot |
| --- | --- | --- |
| Agent | Publish a document to its team, with a note | Publish to another team, or rewrite a version |
| Member | Add a version with author `me` through a viewer action, such as adding an image | Send a raw document, or rewrite a version |

## Rules
- **RN-01** The canvas key is `{meta.date}-{meta.slug}`, and it is unique inside one team.
- **RN-02** The first publish of a key creates the canvas and its version 1.
- **RN-03** A publish of a key that exists adds version N+1, and no version is ever rewritten.
- **RN-04** An invalid document writes nothing: the canvas, the version and the project are one transaction.
- **RN-05** Each publish copies the summary fields of the latest document to the canvas: title, summary, date, kind, project, tags, people, frame count, action count, transcript flag and current version.
- **RN-06** Each version keeps its note (a blank note is no note), its author (`agent` or `me`) and its validation warnings.
- **RN-07** A transcript is stored with its aliases and redactions applied, and the redacted text is never stored.
- **RN-08** A publish that names a base version other than the latest is refused, and nothing is written.
- **RN-09** Two teams can publish the same key, and each team gets its own canvas.

## Flow
### Sequence
```mermaid
sequenceDiagram
  participant A as Agent
  participant M as MCP canvas_publish
  participant V as Validator
  participant DB as SQLite
  A->>M: document, note
  M->>V: validate draft
  alt document is invalid
    V-->>M: errors
    M-->>A: isError with errors
  else document is valid
    V-->>M: warnings and redacted transcript
    M->>DB: begin transaction
    M->>DB: find canvas by team and key
    M->>DB: find or create project from meta.project
    M->>DB: insert version N+1 with changes, note, author, warnings
    M->>DB: update canvas summary and current_version
    M->>DB: commit
    M-->>A: slug, version, url, warnings, changes
  end
```

### State
```mermaid
stateDiagram-v2
  [*] --> no_canvas
  no_canvas --> version_1 : first publish
  version_1 --> version_n : publish same key
  version_n --> version_n : publish same key
  version_n --> version_n : invalid or stale publish writes nothing
```

## Out of scope
- Deleting a canvas or a version.
- The rules of the validator itself (CNV-02).
- Adding an image from the viewer and appending to an agent lab. Those features publish through this one.
