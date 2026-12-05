---
id: CNV-05
title: Browse versions and what changed
module: canvases
roles: [Member, Agent]
depends_on: [CNV-01]
---

## Why
A canvas changes after each round of questions and answers. The user must open any old version and see what each version added, removed or changed, without comparing two JSON files by hand.

## Roles
| Role | Can | Cannot |
| --- | --- | --- |
| Member | Open any version of a canvas of their team and read its changes | Edit or delete a version |
| Agent | Read any version and the version list with `canvas_get` | Read a canvas of another team |

## Rules
- **RN-01** The viewer opens the latest version by default, `?v=N` opens version N, and a version that does not exist answers 404.
- **RN-02** The versions panel lists every version, newest first, with its author, its time, its note ("No note." when there is none) and its count of warnings.
- **RN-03** Each version lists the frame ids it added, removed and changed compared with the version before it, and version 1 adds every frame.
- **RN-04** A frame counts as changed when any part of its JSON differs, and a version with no frame change says "no frame changes".
- **RN-05** On an older version, a banner says "You are viewing vN of M." with a link to the latest.
- **RN-06** When a newer version arrives while the latest is open, a banner offers "Load vM", and the open version does not change by itself.
- **RN-07** `canvas_get` returns the document of a version and the version list, and an unknown version is refused with the number of the latest.

## Flow
### Sequence
```mermaid
sequenceDiagram
  participant U as Member
  participant P as Canvases/Show
  participant S as Server
  U->>P: open /t/studio/c/2026-12-05-standup?v=1
  P->>S: GET with v=1
  S-->>P: version 1, versions desc, canvas current_version 3
  P-->>U: banner "You are viewing v1 of 3."
  U->>P: open the Versions tab
  P-->>U: v3, v2, v1 with author, note and frame changes
  loop every 10 seconds
    P->>S: reload canvas, versions, questions
  end
  S-->>P: current_version 4
  P-->>U: version list shows v4, open version stays v1
```

### Flow
```mermaid
flowchart LR
  prev["frames of version N-1 by id"] --> diff["compare by frame id"]
  curr["frames of version N by id"] --> diff
  diff --> added["added: id only in N"]
  diff --> removed["removed: id only in N-1"]
  diff --> changed["changed: same id, different JSON"]
```

## Out of scope
- A side-by-side diff of the content of a frame.
- Restoring an old version as the latest.
