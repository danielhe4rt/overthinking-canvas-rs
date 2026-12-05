---
id: LAB-02
title: Append to an agent lab and rebuild its history
module: labs
roles: [Agent, Member]
depends_on: [LAB-01, CNV-01, MCP-02]
---

## Why
An agent lab grows one recording at a time: a new case, a new prompt, the runs that go with it. If the agent had to publish the whole document for each change, it could drop a run by mistake, and nobody could see which change moved the score. `canvas_lab_append` adds to one lab and publishes the next version, and the history of the lab is rebuilt from those versions.

## Roles
| Role | Can | Cannot |
| --- | --- | --- |
| Agent | Add variants, cases, runs and cutoffs to a lab of its team, with a note | Remove an item through an append, or append over a version it did not read |
| Member | Read the history of a lab up to the version on screen, with what changed and which cases were fixed or broke | Read in an export the history of a lab that does not allow it |

## Rules
- **RN-01** One `canvas_lab_append` call publishes exactly one new version, by the agent, with the note as the version note.
- **RN-02** An added item with the id of an existing one replaces it (a run by case and variant); the call removes nothing.
- **RN-03** The call is refused, and publishes nothing, when `add` has an unknown key, the lab does not exist, nothing is new, the note is missing, or the result is not a valid document.
- **RN-04** With `base_version`, the call is refused when the latest version is another one.
- **RN-05** The history is not stored: it is rebuilt from the canvas versions by the lab `id`, up to the version on screen.
- **RN-06** A version that leaves the lab the same adds no history entry, and a part that did not change is shared between entries.
- **RN-07** The history shows, per entry, what changed, which cases each variant fixed or broke, and how many runs are older than the last prompt change.
- **RN-08** An export carries the history of a lab only when the lab has `export_history: true`.

## Flow
### Sequence
```mermaid
sequenceDiagram
  participant A as Agent
  participant M as MCP endpoint
  participant L as Lab append action
  participant DB as SQLite
  A->>M: canvas_lab_append slug, lab, add, note, base_version
  M->>L: canvas of the caller team
  L->>DB: read the latest version
  alt base_version is not the latest
    L-->>A: isError, read it again and send the latest base_version
  else add is unknown, lab is missing, or nothing is new
    L-->>A: isError with the reason
  else accepted
    L->>L: upsert items by id, or by case and variant for runs
    L->>L: validate the new document
    L->>DB: save version n plus 1, author agent, note
    L-->>A: slug, version, url, warnings, changes
  end
```

### Flow
```mermaid
flowchart LR
  V1["v1: lab booking-agent"] --> V2["v2: plus case two"]
  V2 --> V3["v3: title of the canvas changed"]
  V3 --> V4["v4: new prompt plus new runs"]
  V1 -.-> E1["entry 1"]
  V2 -.-> E2["entry 2"]
  V3 -.-> N["no entry: lab is the same"]
  V4 -.-> E3["entry 3: fixed and broke per variant"]
```

## Out of scope
- Removing an item from a lab. The agent publishes the whole document again with `canvas_publish`.
- How the reader scores a case (LAB-01).
