---
id: CNV-06
title: Check a version in a headless browser
module: canvases
roles: [Agent, System]
depends_on: [CNV-01]
---

## Why
A valid document can still look broken: a tiny overview, frames on top of frames, cut labels, text that overflows. The agent must see the canvas the way the user sees it, and fix it before it hands over the link.

## Roles
| Role | Can | Cannot |
| --- | --- | --- |
| Agent | Check any version of a canvas of its team, with or without one screenshot per frame | Check a canvas of another team |
| System | Open the version in headless Chromium through a signed link, and take the screenshots | Open a version without a signed link or a session |

## Rules
- **RN-01** The check opens the version through a signed link to `/view?check=1` that works for 15 minutes without a session.
- **RN-02** The check takes the overview at 1600x1000, the thumbnail at 1200x750 in light and dark, the mobile reading mode at 390x844 and, with `frames`, one screenshot per frame, into `storage/app/checks/{team}/{slug}/v{n}/`.
- **RN-03** These are problems: overview zoom below 0.12, aspect ratio outside 0.9 to 2.6, overlapping frames, content that overflows, a link label under a frame, a JavaScript error, an engine that did not boot, and a Chromium that fails.
- **RN-04** `ok` is true only when there is no problem, and warnings from the engine and the version never fail the check.
- **RN-05** A check of the latest version replaces the canvas thumbnails, and a check of an older version does not.
- **RN-06** A canvas or a version that does not exist is refused, and no browser runs.
- **RN-07** A remote agent gets the overview, the mobile view and up to 12 frame screenshots as images in the answer, in place of paths.

## Flow
### Sequence
```mermaid
sequenceDiagram
  participant A as Agent
  participant M as MCP canvas_check
  participant C as Headless Chromium
  participant E as Engine on /view
  participant F as storage/app/checks
  A->>M: slug, version, frames true
  M->>M: signed URL for 15 minutes
  par measure
    M->>C: dump DOM of /view?check=1
    C->>E: boot
    E-->>C: html data-report
  and screenshots, 4 at a time
    M->>C: overview, thumb, thumb dark, mobile, each frame
    C->>F: PNG files
  end
  M->>M: layout problems, JS errors, warnings
  opt version is the latest
    M->>F: copy thumbnails to storage/app/thumbs
  end
  M-->>A: ok, problems, warnings, report, screenshots
```

### Flow
```mermaid
flowchart TD
  report["engine report"] --> zoom{"overview_zoom below 0.12?"}
  zoom -->|yes| p1["problem: frames too small"]
  report --> aspect{"aspect outside 0.9 to 2.6?"}
  aspect -->|yes| p2["problem: move frames between rows"]
  report --> lists["overlaps, overflow, cut_labels"]
  lists -->|any| p3["one problem each"]
  stderr["Chromium stderr"] --> js["Uncaught or ERROR:CONSOLE"]
  js -->|any| p4["problem: JS error"]
  p1 --> verdict{"problems empty?"}
  p2 --> verdict
  p3 --> verdict
  p4 --> verdict
  verdict -->|yes| ok["ok true"]
  verdict -->|no| fail["ok false"]
```

## Out of scope
- Comparing screenshots with a reference image.
- The content of the engine report. The engine owns it.
