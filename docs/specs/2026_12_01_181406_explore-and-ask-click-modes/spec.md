---
id: ENG-03
title: Explore and Ask click modes
module: engine
roles: [Member]
depends_on: [ENG-02]
---

## Why
A click on an item can mean two things: "tell me more" or "I have a question". The agent writes extra context for some items as `detail`, and the reader also needs to pin questions to any item. Two click modes keep these apart, so a reader who explores does not open a question form by accident. The same click also lets the reader point at an item for an image.

## Roles
| Role | Can | Cannot |
| --- | --- | --- |
| Member | Read the details of an item, start a question on any item, and point at an item | Use the click modes outside the viewer |

## Rules
- **RN-01** The click modes exist only in the embedded engine. The bar has Explore and Ask, Explore is the default, and the choice is saved in `localStorage` as `oc.interact` for every canvas.
- **RN-02** In Explore, each item with a `detail` gets a blue dot. A click on an item sends `detail` with the anchor, label, frame id and the rendered title, body and refs of the closest item with a detail; a click where no item has a detail does nothing.
- **RN-03** In Ask, a click on an item sends `ask` with the innermost anchor under the cursor, its label and its frame id.
- **RN-04** Alt+click sends `ask` in both modes.
- **RN-05** Hover shows an outline and a pill on the item: "details" when Explore applies to it, "ask" otherwise. A click on the pill does the same as the pill says. On touch, a press of 450 ms shows the pill.
- **RN-06** Without Alt, a click that ends a drag of more than 6 px, or that lands on a link, button, checkbox or input, opens nothing.
- **RN-07** A `detail` without a title uses the item label as title, and its body splits into paragraphs at blank lines with mini-markdown.
- **RN-08** When the page sends `pick`, the pill says "point here" and the outline turns green; the next click on an item sends `picked`, and Esc sends `pick-cancel`.

## Flow
### Flow
```mermaid
flowchart TD
  C["Click on an item"] --> A{"Alt pressed?"}
  A -- yes --> ASK["Send ask"]
  A -- no --> P{"Pick mode?"}
  P -- yes --> PK["Send picked"]
  P -- no --> D{"Drag or control?"}
  D -- yes --> N["Do nothing"]
  D -- no --> M{"Mode"}
  M -- Explore --> H{"Item or parent has detail?"}
  H -- yes --> DET["Send detail, page opens Details tab"]
  H -- no --> N
  M -- Ask --> ASK
```

### State
```mermaid
stateDiagram-v2
  [*] --> explore
  explore --> ask_mode: click Ask
  ask_mode --> explore: click Explore
  explore --> picking: page sends pick
  ask_mode --> picking: page sends pick
  picking --> explore: picked or Esc, saved mode explore
  picking --> ask_mode: picked or Esc, saved mode ask
```

## Out of scope
- The question form, its label rules and what happens after `ask` (questions module).
- The image form that uses `picked` (assets module).

## History

- **2026-12-01 18:14** Created (406802e).
- **2026-12-01 22:17** Ask on touch by pressing and holding an item (2c93869). S5, RN-05.
- **2026-12-02 09:57** Added the Explore mode: a click opens the item detail, and Ask moves to its own mode and to Alt+click (2bca860). S1, S2, S4, RN-01, RN-02, RN-04.
