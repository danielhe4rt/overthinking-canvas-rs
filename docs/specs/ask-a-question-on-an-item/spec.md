---
id: QST-01
title: Ask a question on an item
module: questions
roles: [Member]
depends_on: []
---

## Why
A question about a canvas is only useful when the agent knows which item it is about. The viewer pins each question to the clicked item of one version and keeps a copy of that item. Without the pin, the person has to explain the context again, and the context is lost when the item changes.

## Roles
| Role | Can | Cannot |
| --- | --- | --- |
| Member | Ask a question on any item of a canvas of their team | Ask on a canvas of another team |
| Visitor | Nothing | Ask a question |

## Rules
- **RN-01** A question is pinned to an anchor, a JSON Pointer that starts at a frame, such as `/frames/5/body/0/items/2`.
- **RN-02** The anchor must resolve in the document of the version where the person asks, or the question is refused on `anchor`.
- **RN-03** The version must exist in this canvas, and the body must have text after trimming and at most 4000 characters.
- **RN-04** The question stores a snapshot of the anchored item and the `id` of its frame, as they are in that version.
- **RN-05** The label is the label the viewer sends; when it is empty, it is the first text of the item; when the item has no text, it is the frame title.
- **RN-06** The label has no mini-markdown and has at most 120 characters.
- **RN-07** A new question starts with status `open` and keeps the version number where it was asked.
- **RN-08** Only a member of the canvas team can ask; anybody else gets a 404 and nothing is stored.

## Flow
### Sequence
```mermaid
sequenceDiagram
  actor Member
  participant Engine as "Engine iframe"
  participant Page as "Canvases Show page"
  participant Daemon
  participant DB as SQLite
  Member->>Engine: Ask on an item
  Engine->>Page: ask with anchor, label, frame_id
  Page->>Member: New question form with the label
  Member->>Page: Write the body and click Ask
  Page->>Daemon: POST questions with version, anchor, label, body
  Daemon->>DB: Load the version document
  alt anchor resolves and body has text
    Daemon->>DB: Insert question with item snapshot, frame_id, status open
    Daemon-->>Page: Redirect back
  else invalid input
    Daemon-->>Page: Redirect back with errors on anchor, version or body
  end
```

### Flow
```mermaid
flowchart TD
  A["Label sent by the viewer"] --> B{"Has text after markdown is removed?"}
  B -- yes --> L["Use it"]
  B -- no --> C{"Item has a text field?"}
  C -- yes --> D["Use the first text of the item"]
  C -- no --> E["Use the frame title"]
  L --> T["Cut to 120 characters"]
  D --> T
  E --> T
```

## Out of scope
- How the engine turns a click into an anchor (Explore and Ask click modes).
- Editing or deleting a question.
