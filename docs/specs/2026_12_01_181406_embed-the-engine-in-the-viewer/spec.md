---
id: ENG-02
title: Embed the engine in the viewer
module: engine
roles: [Member]
depends_on: [ENG-01]
---

## Why
The viewer page shows the canvas in an iframe and the questions in a side panel. The two must talk: the panel needs to know which item was clicked, and the canvas needs to show how many questions sit on each item. A `postMessage` bridge with a fixed contract does this. Without it, a question has no item and an item has no question count.

## Roles
| Role | Can | Cannot |
| --- | --- | --- |
| Member | See question badges on items, open the questions of an item, and jump from a question to its item | Send bridge messages from another origin |

## Rules
- **RN-01** The bridge exists only when the payload has `embed: true`; after each boot the engine sends `ready` with `slug` and `version`.
- **RN-02** Every message is `{ source, type, ... }` with source `oc-canvas` (engine to page) or `oc-host` (page to engine); each side drops a message whose origin is not its own, whose window is not the other side, or whose type it does not know.
- **RN-03** After each `ready`, and each time the question counts change, the page sends `badges` with `{anchor: count}`.
- **RN-04** The engine draws a badge with the count (`99+` above 99) at the element of each anchor, or of its closest rendered parent; anchors outside `/frames/` and counts below 1 are ignored, and counts on the same element add up.
- **RN-05** A click on a badge sends `open` with the anchor, and the page lists only the questions of that anchor.
- **RN-06** `focus` flies the camera to the frame of the anchor and flashes the item; a `focus` that arrives before boot runs after boot.
- **RN-07** `transcript` with a timestamp opens the transcript drawer at that block.

## Flow
### Sequence
```mermaid
sequenceDiagram
  participant Page as "Canvases Show page"
  participant Engine as "Engine iframe"
  actor Member
  Engine->>Page: ready with slug and version
  Page->>Engine: badges with anchor counts
  Engine->>Member: Badge 2 on the item
  Member->>Engine: Click the badge
  Engine->>Page: open with anchor
  Page->>Member: Questions of that anchor
  Member->>Page: Click a question
  Page->>Engine: focus with anchor
  Engine->>Member: Camera flies to the item and flashes it
```

### Flow
```mermaid
flowchart LR
  E["Engine (oc-canvas)"] -- "ready, ask, detail, open, image, picked, pick-cancel" --> P["Page (oc-host)"]
  P -- "badges, focus, transcript, pick, pick-cancel" --> E
```

## Out of scope
- What the page does with a question after `ask` (questions module).
- The `ask`, `detail`, `pick` and `picked` messages (ENG-03) and `image` (ENG-08).

## History

- **2026-12-01 18:14** Created (406802e).
- **2026-12-01 22:18** The viewer hides the canvas chrome that the page already shows (a08e966).
