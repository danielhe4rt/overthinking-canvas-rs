---
id: ENG-08
title: Image board and lightbox
module: engine
roles: [Agent, Member]
depends_on: [ENG-01, ENG-02]
---

## Why
Screenshots are evidence: a broken login page, a dashboard, an error dialog. The `imageboard` block shows them on the canvas with a caption and a link to the item they are about. A lightbox shows them full screen, one after another. Without the board, screenshots live in a chat and lose their context.

## Roles
| Role | Can | Cannot |
| --- | --- | --- |
| Agent | Publish an `imageboard` with `src`, `width`, `height`, `caption` and `points_to` | Point to a frame or anchor that does not exist |
| Member | Open any image full screen, page through all of them, jump to the item an image points to, and paste or drop an image in the viewer | Edit an image in the engine |

## Rules
- **RN-01** An image board is a `mural` (polaroids with a small rotation fixed by the index) or a `grid`. In reading mode every board is a grid of columns at least 220 px wide.
- **RN-02** Each image has its `width` and `height` and loads eagerly; each item carries `data-anchor` at `/items/n`.
- **RN-03** Boot waits up to 4 s for the images. An image that fails becomes the placeholder "The image did not load" with the host name, and adds the warning `image did not load: <src>`.
- **RN-04** The caption accepts mini-markdown. The `points_to` chip reads "→ label", where the label is `points_to.label`, else the frame title or item label, else the host of the URL.
- **RN-05** A click on an image, or Enter on it, opens the lightbox full screen with the caption, the chip and an "i / n" counter over every loaded image of the canvas, in document order.
- **RN-06** Left and right arrows, the arrow buttons and a swipe go to the previous and next image and wrap around. Esc, Close or a click on the background closes it and gives the focus back.
- **RN-07** A chip that points to a frame or anchor closes the lightbox and flies to that item; a chip with a URL opens it in a new tab.
- **RN-08** In the viewer, Ctrl+V with an image outside a text field, or a drop of image files, sends `image` with the file and the anchor of the board under the pointer (or `null`). While a file is dragged, the overlay "Drop to add to the image board" shows, and a drop with no image shows "Images only: png, jpg, gif, or webp".

## Flow
### State
```mermaid
stateDiagram-v2
  [*] --> closed
  closed --> open: click or Enter on an image
  open --> open: arrow key, button or swipe
  open --> closed: Esc, Close or background click
  open --> flying: chip to a frame or anchor
  flying --> closed: camera flies and flashes the item
  open --> open: chip to a URL opens a new tab
```

### Sequence
```mermaid
sequenceDiagram
  actor Member
  participant Engine as "Engine iframe"
  participant Page as "Viewer page"
  Member->>Engine: Hover the board in frame evidence and press Ctrl+V
  Engine->>Page: image with file and target anchor of the board
  Page->>Member: New image form with preview
  Member->>Engine: Drag two PNG files over the canvas
  Engine->>Member: Overlay and highlighted board
  Member->>Engine: Drop them
  Engine->>Page: image for each file with the board under the drop point
```

## Out of scope
- The upload to WaifuVault and the new version with the image (assets module).
- The New image form in the panel (assets module).
- Refusing a `points_to` that does not resolve, at validation (assets module).
