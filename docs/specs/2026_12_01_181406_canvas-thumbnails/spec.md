---
id: CNV-07
title: Show a thumbnail of each canvas
module: canvases
roles: [Member, System]
depends_on: [CNV-01, CNV-06]
---

## Why
A list of titles is slow to scan. A picture of the canvas, in the theme the user reads in, lets the user spot the right canvas at a glance. The picture must follow the latest version without any step from the agent.

## Roles
| Role | Can | Cannot |
| --- | --- | --- |
| Member | See the thumbnails of the canvases of their team | Load a file outside the thumbnails folder |
| System | Take the light and dark thumbnails of the latest version in the background | Block a publish while it takes them |

## Rules
- **RN-01** After each publish of a new version, the System takes the light and dark thumbnails of the latest version in the background.
- **RN-02** The System takes thumbnails only while the daemon runs as a server, so a publish from a console command or a test takes none.
- **RN-03** The thumbnails are stored at `storage/app/thumbs/{team}/{slug}.png` and `{slug}.dark.png`.
- **RN-04** The card shows the dark thumbnail in the dark theme when it exists, the light one dimmed when it does not, and a sketch from the frame count and people colors when there is no thumbnail.
- **RN-05** The thumbnail URL carries the current version, so the browser never shows the picture of an older version.
- **RN-06** `canvases:thumbnails` takes the thumbnails of every canvas again, prints each slug, and exits with an error when one fails.
- **RN-07** The thumbnail route serves only files inside `storage/app/thumbs`, and anything else answers 404.

## Flow
### Sequence
```mermaid
sequenceDiagram
  participant A as Agent
  participant S as Server
  participant B as Background task
  participant C as Headless Chromium
  participant L as Canvases/Index
  A->>S: canvas_publish
  S-->>A: slug, version 2, url
  S->>B: refresh thumbnail of the canvas
  par light
    B->>C: /view?v=2 with hash thumb at 1200x750
  and dark
    B->>C: /view?v=2 with hash thumb and dark at 1200x750
  end
  B->>S: store thumb_path and thumb_dark_path
  L->>S: poll canvases
  S-->>L: thumb_url with v=2, thumb_dark_url
```

### Flow
```mermaid
flowchart TD
  card["card"] --> has{"thumb_url?"}
  has -->|no| sketch["sketch from frame_count and people colors"]
  has -->|yes| theme{"dark theme?"}
  theme -->|no| light["light thumbnail"]
  theme -->|yes| dark{"thumb_dark_url?"}
  dark -->|yes| darkimg["dark thumbnail"]
  dark -->|no| dimmed["light thumbnail, dimmed"]
```

## Out of scope
- Thumbnails of older versions.
- A thumbnail in the viewer page.

## History

- **2026-12-01 18:14** Created (3667dff).
- **2026-12-02 00:22** Thumbnails are stored per team (8302d72). RN-03.
- **2026-12-03 19:04** A dark thumbnail is taken with the light one, and the dark theme shows it (0f502a2). S3, RN-01, RN-04.
