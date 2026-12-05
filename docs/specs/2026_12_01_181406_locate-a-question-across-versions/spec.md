---
id: QST-02
title: Find a question in other versions
module: questions
roles: [Member]
depends_on: [QST-01]
---

## Why
A canvas gets new versions after a person asks. The question must still show on its item when the item is still there, and must never show on a different item that moved into its place. Without this check, an old question lands on the wrong item, or it disappears when the canvas changes.

## Roles
| Role | Can | Cannot |
| --- | --- | --- |
| Member | See every question of a canvas of their team on any version, and jump to its item | See questions of another team |

## Rules
- **RN-01** A question shows on version M when its anchor resolves in M and the frame at the same index in M has the same `id` as when it was asked.
- **RN-02** The question panel of a canvas lists every question of that canvas on every version, open first, and marks each one as located or not in the version on screen.
- **RN-03** A question that is not located in the version on screen says "not in this version" and links to the version where it was asked.
- **RN-04** The engine shows a badge on each anchor with the number of questions located in the version on screen.
- **RN-05** Opening a canvas with `?q=<id>` opens the question panel, expands that question, and flies to its item when it is located.
- **RN-06** Clicking a badge filters the panel to the questions of that item and expands the question when there is only one.

## Flow
### Flow
```mermaid
flowchart TD
  Q["Question asked on v1: anchor /frames/5/body/0/items/2, frame acoes"] --> R{"Anchor resolves in vM?"}
  R -- no --> OFF["Not located in vM"]
  R -- yes --> F{"Frame 5 of vM has id acoes?"}
  F -- no --> OFF
  F -- yes --> ON["Located in vM"]
  ON --> B["Badge on the anchor and Show on canvas"]
  OFF --> N["Card says not in this version, with a link to v1"]
```

### Sequence
```mermaid
sequenceDiagram
  actor Member
  participant Page as "Canvases Show page"
  participant Engine as "Engine iframe"
  Member->>Page: Open the canvas at v1 with q=7
  Page->>Page: Open the panel and expand question 7
  Engine-->>Page: ready
  Page->>Engine: badges with the located anchors
  alt question 7 is located
    Page->>Engine: focus on its anchor
    Engine->>Member: Fly to the item and flash it
  end
  Member->>Engine: Click a badge
  Engine->>Page: open with the anchor
  Page->>Member: Panel filtered to the questions of that item
```

## Out of scope
- Moving a question to a new anchor when the agent reorders items.
- How the engine draws the badge and the flash.
