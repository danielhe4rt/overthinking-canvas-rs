---
id: AST-02
title: Member adds an image from the canvas page
module: assets
roles: [Member]
depends_on: [AST-01, AST-06]
---

## Why
A member often has the evidence on the clipboard: a screenshot of a bug, a chart, a photo of a whiteboard. Without this feature, the member must ask the agent to upload the file and publish again. The image must land on the right image board, with a caption and an optional pointer to an item or a URL.

## Roles
| Role | Can | Cannot |
| --- | --- | --- |
| Member | Add an image with a caption to a canvas of the team | Add an image to a canvas of another team |
| Member | Point the image at a URL or at an item of the canvas | Point the image at both at once |

## Rules
- **RN-01** The "New image" form opens from the "Add image" button, from Ctrl+V on the page, or from an image that the member pastes or drops on the canvas. It shows a preview of the file.
- **RN-02** The caption is required, has at most 500 characters and cannot be only spaces.
- **RN-03** "Points to" is nothing, an http or https URL, or an item picked on the canvas, never both. A picked anchor must resolve in the version on screen.
- **RN-04** The daemon refuses bad input before the upload: nothing goes to WaifuVault and no version is added.
- **RN-05** A good upload publishes a new version from the latest version, with author `me` and the note `image: <caption without markdown, at most 60 characters>`.
- **RN-06** The image goes to the image board under the pointer when that board is still in the same frame of the latest version. If not, it goes to the first image board. If there is none, a new frame `images` (or `images-2`, and so on) titled "Images" holds it, on a new layout row when the canvas has rows.
- **RN-07** After the upload, the member lands on the latest version with the notice "image added". A WaifuVault failure shows on the file field.

## Flow
### Flow
```mermaid
flowchart TD
  A["Member pastes, drops or picks a file"] --> B["New image form with preview"]
  B --> C{"Input valid?"}
  C -- no --> E["Error on the field, nothing sent"]
  C -- yes --> D["Upload to WaifuVault, reuse by sha256"]
  D -- fails --> F["Error on the file field"]
  D -- ok --> G{"Target board still in its frame on the latest version?"}
  G -- yes --> H["Append to that board"]
  G -- no --> I{"Any imageboard in the canvas?"}
  I -- yes --> J["Append to the first board"]
  I -- no --> K["New frame images with one board"]
  H --> L["Publish new version, author me"]
  J --> L
  K --> L
  L --> M["Redirect to latest version, notice image added"]
```

### Sequence
```mermaid
sequenceDiagram
  participant P as Member on Canvases Show
  participant E as Engine iframe
  participant S as Daemon
  participant W as WaifuVault
  P->>E: Ctrl+V over an image board
  E->>P: image message with file and target anchor
  P->>E: pick
  E->>P: picked anchor, label and frame_id
  P->>S: POST images with file, caption, version, target, points_to
  S->>W: PUT file
  W-->>S: url and token
  S->>S: publish version N+1, author me
  S-->>P: redirect to the latest version, image added
```

## Out of scope
- The paste and drop handling inside the canvas, and the pick mode. The engine owns them.
- Removing or reordering an image on a board.
